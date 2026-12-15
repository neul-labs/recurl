use std::env;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

/// Engine types available for execution
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EngineType {
    /// Standard curl engine (curl_engine)
    Curl,
    /// Chrome impersonation (curl_chrome)
    Chrome,
    /// Firefox impersonation (curl_ff)
    Firefox,
    /// Safari impersonation (curl_safari)
    Safari,
}

impl EngineType {
    /// Get the binary name for this engine type
    pub fn binary_name(&self) -> &'static str {
        match self {
            EngineType::Curl => "curl_engine",
            EngineType::Chrome => "curl_chrome",
            EngineType::Firefox => "curl_ff",
            EngineType::Safari => "curl_safari",
        }
    }

    /// Parse from profile name
    pub fn from_profile(profile: &str) -> Option<Self> {
        match profile.to_lowercase().as_str() {
            "chrome" | "chrome119" | "chrome120" => Some(EngineType::Chrome),
            "firefox" | "ff" | "firefox121" => Some(EngineType::Firefox),
            "safari" => Some(EngineType::Safari),
            _ => None,
        }
    }
}

/// Where an engine binary was found
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineSource {
    /// `RECURL_ENGINE_PATH`
    EnvVar,
    /// Shipped next to the recurl binary (`bin/` or the same directory)
    Bundled,
    /// Plain `curl` from `PATH`: no TLS impersonation
    SystemCurl,
}

/// A resolved engine binary and how it was found
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineLocation {
    pub path: PathBuf,
    pub source: EngineSource,
}

/// Find the curl_engine binary
pub fn find_curl_engine() -> io::Result<PathBuf> {
    find_engine(EngineType::Curl)
}

/// Find the curl_engine binary and report where it came from
pub fn locate_curl_engine() -> io::Result<EngineLocation> {
    locate_engine(EngineType::Curl)
}

/// Find an engine binary by type
pub fn find_engine(engine_type: EngineType) -> io::Result<PathBuf> {
    locate_engine(engine_type).map(|location| location.path)
}

/// Find an engine binary by type and report where it came from
pub fn locate_engine(engine_type: EngineType) -> io::Result<EngineLocation> {
    let exe_dir = env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf));
    resolve_engine(
        engine_type,
        env::var_os("RECURL_ENGINE_PATH"),
        exe_dir.as_deref(),
        || which::which("curl").ok(),
    )
}

/// Lookup order behind [`locate_engine`], with its inputs passed in so it can
/// be tested without touching the process environment.
fn resolve_engine(
    engine_type: EngineType,
    env_path: Option<OsString>,
    exe_dir: Option<&Path>,
    system_curl: impl FnOnce() -> Option<PathBuf>,
) -> io::Result<EngineLocation> {
    let binary_name = engine_binary_name(engine_type.binary_name());

    // 1. RECURL_ENGINE_PATH (curl_engine only). An explicit setting that does
    //    not point at a usable binary is an error: falling back would silently
    //    run without the impersonation the variable was set up for.
    if engine_type == EngineType::Curl {
        if let Some(path) = env_path.filter(|p| !p.is_empty()) {
            let path = PathBuf::from(path);
            check_engine_override(&path)?;
            return Ok(EngineLocation {
                path,
                source: EngineSource::EnvVar,
            });
        }
    }

    // 2. Check relative to the recurl binary (bin/ subdirectory, then same directory)
    if let Some(exe_dir) = exe_dir {
        for candidate in [
            exe_dir.join("bin").join(&binary_name),
            exe_dir.join(&binary_name),
        ] {
            if candidate.exists() {
                return Ok(EngineLocation {
                    path: candidate,
                    source: EngineSource::Bundled,
                });
            }
        }
    }

    // 3. Check system PATH (fallback to system curl for development)
    if engine_type == EngineType::Curl {
        if let Some(path) = system_curl() {
            return Ok(EngineLocation {
                path,
                source: EngineSource::SystemCurl,
            });
        }
    }

    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!(
            "{} not found. Set RECURL_ENGINE_PATH or install recurl properly.",
            binary_name
        ),
    ))
}

/// Check that a `RECURL_ENGINE_PATH` value names an existing (and, on Unix,
/// executable) file.
fn check_engine_override(path: &Path) -> io::Result<()> {
    let metadata = std::fs::metadata(path).map_err(|_| {
        io::Error::new(
            io::ErrorKind::NotFound,
            format!("RECURL_ENGINE_PATH={} does not exist", path.display()),
        )
    })?;
    if !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("RECURL_ENGINE_PATH={} is not a file", path.display()),
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("RECURL_ENGINE_PATH={} is not executable", path.display()),
            ));
        }
    }
    Ok(())
}

/// Get the platform-specific binary name
fn engine_binary_name(name: &str) -> String {
    if cfg!(windows) {
        format!("{}.exe", name)
    } else {
        name.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_type_binary_name() {
        assert_eq!(EngineType::Curl.binary_name(), "curl_engine");
        assert_eq!(EngineType::Chrome.binary_name(), "curl_chrome");
        assert_eq!(EngineType::Firefox.binary_name(), "curl_ff");
        assert_eq!(EngineType::Safari.binary_name(), "curl_safari");
    }

    #[test]
    fn test_engine_type_from_profile() {
        assert_eq!(EngineType::from_profile("chrome"), Some(EngineType::Chrome));
        assert_eq!(EngineType::from_profile("Chrome"), Some(EngineType::Chrome));
        assert_eq!(
            EngineType::from_profile("firefox"),
            Some(EngineType::Firefox)
        );
        assert_eq!(EngineType::from_profile("ff"), Some(EngineType::Firefox));
        assert_eq!(EngineType::from_profile("safari"), Some(EngineType::Safari));
        assert_eq!(EngineType::from_profile("unknown"), None);
    }

    #[test]
    fn test_engine_binary_name_windows() {
        // This test checks the function, not the cfg! macro
        let name = engine_binary_name("curl_engine");
        if cfg!(windows) {
            assert_eq!(name, "curl_engine.exe");
        } else {
            assert_eq!(name, "curl_engine");
        }
    }

    /// Scratch directory removed on drop (avoids a tempfile dev-dependency).
    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            use std::sync::atomic::{AtomicUsize, Ordering};
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = env::temp_dir().join(format!(
                "recurl-engine-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&path).unwrap();
            TempDir(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn write_engine(dir: &Path, name: &str, executable: bool) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, "#!/bin/sh\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = if executable { 0o755 } else { 0o644 };
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        }
        #[cfg(not(unix))]
        let _ = executable;
        path
    }

    fn system_curl() -> Option<PathBuf> {
        Some(PathBuf::from("/usr/bin/curl"))
    }

    #[test]
    fn engine_path_that_does_not_exist_is_an_error() {
        let dir = TempDir::new();
        let missing = dir.path().join("no-such-curl");
        let err = resolve_engine(
            EngineType::Curl,
            Some(missing.clone().into_os_string()),
            None,
            system_curl,
        )
        .unwrap_err();
        assert_eq!(
            err.to_string(),
            format!("RECURL_ENGINE_PATH={} does not exist", missing.display())
        );
    }

    #[test]
    fn engine_path_that_exists_is_used() {
        let dir = TempDir::new();
        let engine = write_engine(dir.path(), "my-curl", true);
        let location = resolve_engine(
            EngineType::Curl,
            Some(engine.clone().into_os_string()),
            None,
            system_curl,
        )
        .unwrap();
        assert_eq!(
            location,
            EngineLocation {
                path: engine,
                source: EngineSource::EnvVar
            }
        );
    }

    #[cfg(unix)]
    #[test]
    fn engine_path_that_is_not_executable_is_an_error() {
        let dir = TempDir::new();
        let engine = write_engine(dir.path(), "my-curl", false);
        let err = resolve_engine(
            EngineType::Curl,
            Some(engine.into_os_string()),
            None,
            system_curl,
        )
        .unwrap_err();
        assert!(err.to_string().ends_with("is not executable"), "{err}");
    }

    #[test]
    fn engine_path_that_is_a_directory_is_an_error() {
        let dir = TempDir::new();
        let err = resolve_engine(
            EngineType::Curl,
            Some(dir.path().as_os_str().to_owned()),
            None,
            system_curl,
        )
        .unwrap_err();
        assert!(err.to_string().ends_with("is not a file"), "{err}");
    }

    #[test]
    fn bundled_engine_wins_over_system_curl() {
        let dir = TempDir::new();
        std::fs::create_dir(dir.path().join("bin")).unwrap();
        let engine = write_engine(
            &dir.path().join("bin"),
            &engine_binary_name("curl_engine"),
            true,
        );
        let location =
            resolve_engine(EngineType::Curl, None, Some(dir.path()), system_curl).unwrap();
        assert_eq!(location.path, engine);
        assert_eq!(location.source, EngineSource::Bundled);
    }

    #[test]
    fn system_curl_is_the_last_resort() {
        let dir = TempDir::new();
        let location =
            resolve_engine(EngineType::Curl, None, Some(dir.path()), system_curl).unwrap();
        assert_eq!(location.source, EngineSource::SystemCurl);
        // An empty variable counts as unset.
        let location = resolve_engine(
            EngineType::Curl,
            Some(OsString::new()),
            Some(dir.path()),
            system_curl,
        )
        .unwrap();
        assert_eq!(location.source, EngineSource::SystemCurl);
    }

    #[test]
    fn impersonation_engines_ignore_engine_path_and_system_curl() {
        let dir = TempDir::new();
        let err = resolve_engine(
            EngineType::Chrome,
            Some(OsString::from("/no/such/curl")),
            Some(dir.path()),
            system_curl,
        )
        .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        assert!(err.to_string().starts_with("curl_chrome"), "{err}");
    }
}
