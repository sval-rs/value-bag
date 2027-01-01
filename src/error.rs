use crate::std::fmt;

/// An error encountered while working with structured data.
#[derive(Debug)]
pub struct Error {
    inner: Inner,
}

#[derive(Debug)]
enum Inner {
    #[cfg(all(feature = "alloc", feature = "error-core"))]
    Boxed(alloc_support::BoxedError),
    Msg(&'static str),
    Fmt,
}

impl Error {
    /// Create an error from a message.
    pub fn msg(msg: &'static str) -> Self {
        Error {
            inner: Inner::Msg(msg),
        }
    }

    #[cfg(feature = "serde1")]
    pub(crate) fn try_boxed(msg: &'static str, e: impl fmt::Display) -> Self {
        #[cfg(all(feature = "alloc", feature = "error-core"))]
        {
            Error::boxed(format!("{msg}: {e}"))
        }
        #[cfg(not(all(feature = "alloc", feature = "error-core")))]
        {
            let _ = e;
            Error::msg(msg)
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use self::Inner::*;
        match self.inner {
            #[cfg(all(feature = "alloc", feature = "error-core"))]
            Boxed(ref err) => err.fmt(f),
            Msg(ref msg) => msg.fmt(f),
            Fmt => fmt::Error.fmt(f),
        }
    }
}

impl From<fmt::Error> for Error {
    fn from(_: fmt::Error) -> Self {
        Error { inner: Inner::Fmt }
    }
}

#[cfg(feature = "error-core")]
mod error_support {
    use super::*;
    use crate::std::error;

    impl error::Error for Error {
        fn source(&self) -> Option<&(dyn error::Error + 'static)> {
            match self.inner {
                #[cfg(feature = "alloc")]
                Inner::Boxed(ref err) => err.source(),
                _ => None,
            }
        }
    }
}

#[cfg(all(feature = "alloc", feature = "error-core"))]
mod alloc_support {
    use super::*;
    use crate::std::{boxed::Box, error};

    pub(crate) type BoxedError = Box<dyn error::Error + Send + Sync>;

    impl Error {
        /// Create an error from a standard error type.
        pub fn boxed<E>(err: E) -> Self
        where
            E: Into<BoxedError>,
        {
            Error {
                inner: Inner::Boxed(err.into()),
            }
        }
    }
}

#[cfg(all(feature = "std", feature = "error-core"))]
mod std_support {
    use super::*;
    use crate::std::io;

    impl From<io::Error> for Error {
        fn from(err: io::Error) -> Self {
            Error::boxed(err)
        }
    }
}

#[cfg(all(test, feature = "alloc", feature = "error-core"))]
mod tests {
    use super::*;
    use crate::std::{
        error::{self, Error as _},
        string::ToString,
    };

    #[test]
    fn boxed_error_keeps_source() {
        #[derive(Debug)]
        struct Outer(fmt::Error);

        impl fmt::Display for Outer {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("outer")
            }
        }

        impl error::Error for Outer {
            fn source(&self) -> Option<&(dyn error::Error + 'static)> {
                Some(&self.0)
            }
        }

        let err = Error::boxed(Outer(fmt::Error));

        assert_eq!("outer", err.to_string());
        assert!(err.source().unwrap().is::<fmt::Error>());
    }

    #[test]
    fn msg_has_no_source() {
        assert!(Error::msg("a message").source().is_none());
    }
}
