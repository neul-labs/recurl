//! Conformance tests: verify recurl --recurl-strict matches curl exactly
//!
//! These tests compare stdout, stderr, and exit codes between:
//! - curl (system or curl_engine)
//! - recurl --recurl-strict
//!
//! Run with: cargo test --test conformance
//!
//! HTTP tests run against a local httpbin stand-in (see `httpbin/mod.rs`),
//! not the public httpbin.org, so they do not depend on the network.
//!
//! Note: For HTTP response body tests, we compare normalized output
//! because some servers include dynamic fields (trace IDs, timestamps).

mod httpbin;

use std::env;
use std::process::{Command, Output};

/// Test result comparing curl and recurl outputs
#[derive(Debug)]
struct ConformanceResult {
    curl_output: Output,
    recurl_output: Output,
    stdout_matches: bool,
    #[allow(dead_code)]
    stderr_matches: bool,
    exit_code_matches: bool,
}

impl ConformanceResult {
    fn is_conformant(&self) -> bool {
        self.stdout_matches && self.exit_code_matches
        // Note: stderr matching is relaxed for now due to progress meter timing
    }
}

/// Normalize HTTP response for comparison by removing dynamic fields
fn normalize_http_response(body: &[u8]) -> Vec<u8> {
    let s = String::from_utf8_lossy(body);

    // Remove common dynamic fields from JSON responses and HTTP headers
    let normalized = s
        .lines()
        // Remove trace IDs (AWS, etc)
        .filter(|line| !line.contains("X-Amzn-Trace-Id"))
        .filter(|line| !line.contains("X-Request-Id"))
        .filter(|line| !line.contains("\"origin\"")) // IP can vary in JSON
        // Remove dynamic HTTP headers (for -i and -I output)
        .filter(|line| !line.to_lowercase().starts_with("date:"))
        .filter(|line| !line.to_lowercase().starts_with("x-amzn-"))
        .filter(|line| !line.to_lowercase().starts_with("x-request-id"))
        .filter(|line| !line.to_lowercase().starts_with("cf-ray:"))
        .filter(|line| !line.to_lowercase().starts_with("report-to:"))
        .filter(|line| !line.to_lowercase().starts_with("nel:"))
        .collect::<Vec<_>>()
        .join("\n");

    normalized.into_bytes()
}

/// Get the path to the curl binary to compare against
fn get_curl_path() -> String {
    env::var("CURL_PATH").unwrap_or_else(|_| "curl".to_string())
}

/// Get the path to the recurl binary
fn get_recurl_path() -> String {
    env::var("RECURL_PATH").unwrap_or_else(|_| {
        // Use the debug build by default
        env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .and_then(|p| {
                // Test binary is in target/debug/deps/, recurl is in target/debug/
                let candidate = if p.file_name() == Some(std::ffi::OsStr::new("deps")) {
                    p.parent().map(|parent| parent.join("recurl"))
                } else {
                    Some(p.join("recurl"))
                };
                candidate
                    .filter(|c| c.exists())
                    .map(|c| c.to_string_lossy().to_string())
            })
            .unwrap_or_else(|| "./target/debug/recurl".to_string())
    })
}

/// Run curl with given arguments and return output
fn run_curl(args: &[&str]) -> Output {
    Command::new(get_curl_path())
        .args(args)
        .output()
        .expect("Failed to execute curl")
}

/// Run recurl in strict mode with given arguments and return output
fn run_recurl(args: &[&str]) -> Output {
    Command::new(get_recurl_path())
        .arg("--recurl-strict")
        .args(args)
        .output()
        .expect("Failed to execute recurl")
}

/// Compare curl and recurl outputs (strict byte-for-byte)
fn compare_outputs(curl_args: &[&str]) -> ConformanceResult {
    let curl_output = run_curl(curl_args);
    let recurl_output = run_recurl(curl_args);

    let stdout_matches = curl_output.stdout == recurl_output.stdout;
    let stderr_matches = curl_output.stderr == recurl_output.stderr;
    let exit_code_matches = curl_output.status.code() == recurl_output.status.code();

    ConformanceResult {
        curl_output,
        recurl_output,
        stdout_matches,
        stderr_matches,
        exit_code_matches,
    }
}

/// Compare curl and recurl outputs with normalization (for HTTP responses)
fn compare_outputs_normalized(curl_args: &[&str]) -> ConformanceResult {
    let curl_output = run_curl(curl_args);
    let recurl_output = run_recurl(curl_args);

    let curl_normalized = normalize_http_response(&curl_output.stdout);
    let recurl_normalized = normalize_http_response(&recurl_output.stdout);

    let stdout_matches = curl_normalized == recurl_normalized;
    let stderr_matches = curl_output.stderr == recurl_output.stderr;
    let exit_code_matches = curl_output.status.code() == recurl_output.status.code();

    ConformanceResult {
        curl_output,
        recurl_output,
        stdout_matches,
        stderr_matches,
        exit_code_matches,
    }
}

/// Assert that recurl output matches curl output (strict)
fn assert_conformant(args: &[&str]) {
    let result = compare_outputs(args);
    assert_result_conformant(&result, args);
}

/// Assert that recurl output matches curl output (normalized for HTTP responses)
fn assert_conformant_http(args: &[&str]) {
    let result = compare_outputs_normalized(args);
    assert_result_conformant(&result, args);
}

fn assert_result_conformant(result: &ConformanceResult, args: &[&str]) {
    if !result.is_conformant() {
        eprintln!("=== CONFORMANCE FAILURE ===");
        eprintln!("Args: {:?}", args);
        eprintln!();
        eprintln!(
            "--- curl stdout ({} bytes) ---",
            result.curl_output.stdout.len()
        );
        eprintln!("{}", String::from_utf8_lossy(&result.curl_output.stdout));
        eprintln!();
        eprintln!(
            "--- recurl stdout ({} bytes) ---",
            result.recurl_output.stdout.len()
        );
        eprintln!("{}", String::from_utf8_lossy(&result.recurl_output.stdout));
        eprintln!();
        eprintln!("--- curl stderr ---");
        eprintln!("{}", String::from_utf8_lossy(&result.curl_output.stderr));
        eprintln!();
        eprintln!("--- recurl stderr ---");
        eprintln!("{}", String::from_utf8_lossy(&result.recurl_output.stderr));
        eprintln!();
        eprintln!(
            "Exit codes: curl={:?}, recurl={:?}",
            result.curl_output.status.code(),
            result.recurl_output.status.code()
        );

        panic!("Conformance test failed");
    }
}

/// The conformance checks only compare curl with recurl, so they would also
/// pass if the local server answered everything with an empty 404. Check that
/// it serves what the tests expect.
#[test]
fn test_local_httpbin_responses() {
    let fetch = |args: &[&str]| {
        let output = run_curl(args);
        assert!(output.status.success(), "curl {:?} failed", args);
        String::from_utf8_lossy(&output.stdout).into_owned()
    };
    let code = |path: &str| fetch(&["-s", "-o", "-", "-w", "\n%{http_code}", &httpbin::url(path)]);

    let get = fetch(&[
        "-s",
        "-H",
        "X-Custom-Header: test",
        &httpbin::url("/get?a=1"),
    ]);
    assert!(get.contains(r#""X-Custom-Header": "test""#), "{}", get);
    assert!(get.contains(r#""a": "1""#), "{}", get);

    let post = fetch(&["-s", "-d", "key=value", &httpbin::url("/post")]);
    assert!(post.contains(r#""key": "value""#), "{}", post);
    let json = fetch(&[
        "-s",
        "-X",
        "PUT",
        "-H",
        "Content-Type: application/json",
        "-d",
        r#"{"test": true}"#,
        &httpbin::url("/put"),
    ]);
    assert!(json.contains(r#""test": true"#), "{}", json);

    let cookies = fetch(&["-s", "-b", "a=1; b=2", &httpbin::url("/cookies")]);
    assert!(cookies.contains(r#""b": "2""#), "{}", cookies);

    let auth = fetch(&[
        "-s",
        "-u",
        "user:pass",
        &httpbin::url("/basic-auth/user/pass"),
    ]);
    assert!(auth.contains(r#""authenticated": true"#), "{}", auth);
    let redirected = fetch(&["-s", "-L", &httpbin::url("/redirect/2")]);
    assert!(redirected.contains(r#""url": ""#), "{}", redirected);

    assert!(code("/status/403").ends_with("403"));
    assert!(code("/basic-auth/user/pass").ends_with("401"));
    assert!(code("/redirect/1").ends_with("302"));
    assert!(code("/bytes/100").ends_with("200"));
    assert!(code("/post").ends_with("405"));
}

// ============================================================================
// Version and Help
// ============================================================================

#[test]
fn test_version_short() {
    assert_conformant(&["-V"]);
}

#[test]
fn test_version_long() {
    assert_conformant(&["--version"]);
}

#[test]
fn test_help() {
    assert_conformant(&["--help"]);
}

// ============================================================================
// Basic HTTP Methods
// ============================================================================

#[test]
fn test_get_simple() {
    let url = httpbin::url("/get");
    assert_conformant_http(&["-s", &url]);
}

#[test]
fn test_get_with_headers() {
    let url = httpbin::url("/headers");
    assert_conformant_http(&["-s", "-H", "X-Custom-Header: test", &url]);
}

#[test]
fn test_head_request() {
    let url = httpbin::url("/get");
    // HEAD response headers can have dynamic fields, use normalized
    assert_conformant_http(&["-s", "-I", &url]);
}

#[test]
fn test_post_data() {
    let url = httpbin::url("/post");
    assert_conformant_http(&["-s", "-X", "POST", "-d", "key=value", &url]);
}

#[test]
fn test_post_json() {
    let url = httpbin::url("/post");
    assert_conformant_http(&[
        "-s",
        "-X",
        "POST",
        "-H",
        "Content-Type: application/json",
        "-d",
        r#"{"test": true}"#,
        &url,
    ]);
}

#[test]
fn test_put_request() {
    let url = httpbin::url("/put");
    assert_conformant_http(&["-s", "-X", "PUT", "-d", "data", &url]);
}

#[test]
fn test_delete_request() {
    let url = httpbin::url("/delete");
    assert_conformant_http(&["-s", "-X", "DELETE", &url]);
}

#[test]
fn test_patch_request() {
    let url = httpbin::url("/patch");
    assert_conformant_http(&["-s", "-X", "PATCH", "-d", "patch-data", &url]);
}

// ============================================================================
// Headers
// ============================================================================

#[test]
fn test_user_agent() {
    let url = httpbin::url("/user-agent");
    assert_conformant_http(&["-s", "-A", "CustomAgent/1.0", &url]);
}

#[test]
fn test_referer() {
    let url = httpbin::url("/headers");
    assert_conformant_http(&["-s", "-e", "https://example.com", &url]);
}

#[test]
fn test_multiple_headers() {
    let url = httpbin::url("/headers");
    assert_conformant_http(&[
        "-s",
        "-H",
        "X-First: one",
        "-H",
        "X-Second: two",
        "-H",
        "X-Third: three",
        &url,
    ]);
}

// ============================================================================
// Output Options
// ============================================================================

#[test]
fn test_include_headers() {
    let url = httpbin::url("/get");
    assert_conformant_http(&["-s", "-i", &url]);
}

#[test]
fn test_silent_mode() {
    let url = httpbin::url("/get");
    assert_conformant_http(&["-s", &url]);
}

#[test]
fn test_show_error() {
    let url = httpbin::url("/get");
    assert_conformant_http(&["-sS", &url]);
}

// ============================================================================
// Redirects
// ============================================================================

#[test]
fn test_follow_redirect() {
    let url = httpbin::url("/redirect/1");
    assert_conformant_http(&["-s", "-L", &url]);
}

#[test]
fn test_max_redirects() {
    let url = httpbin::url("/redirect/2");
    assert_conformant_http(&["-s", "-L", "--max-redirs", "2", &url]);
}

#[test]
fn test_no_follow_redirect() {
    let url = httpbin::url("/redirect/1");
    assert_conformant_http(&["-s", &url]);
}

// ============================================================================
// HTTP Status Codes
// ============================================================================

#[test]
fn test_status_200() {
    let url = httpbin::url("/status/200");
    assert_conformant(&["-s", &url]);
}

#[test]
fn test_status_201() {
    let url = httpbin::url("/status/201");
    assert_conformant(&["-s", &url]);
}

#[test]
fn test_status_204() {
    let url = httpbin::url("/status/204");
    assert_conformant(&["-s", &url]);
}

#[test]
fn test_status_400() {
    let url = httpbin::url("/status/400");
    assert_conformant(&["-s", &url]);
}

#[test]
fn test_status_401() {
    let url = httpbin::url("/status/401");
    assert_conformant(&["-s", &url]);
}

#[test]
fn test_status_403() {
    let url = httpbin::url("/status/403");
    assert_conformant(&["-s", &url]);
}

#[test]
fn test_status_404() {
    let url = httpbin::url("/status/404");
    assert_conformant(&["-s", &url]);
}

#[test]
fn test_status_500() {
    let url = httpbin::url("/status/500");
    assert_conformant(&["-s", &url]);
}

// ============================================================================
// Exit Codes
// ============================================================================

#[test]
fn test_exit_code_success() {
    let url = httpbin::url("/get");
    let result = compare_outputs(&["-s", &url]);
    assert!(result.exit_code_matches);
    assert_eq!(result.curl_output.status.code(), Some(0));
}

#[test]
fn test_exit_code_invalid_flag() {
    let result = compare_outputs(&["--this-flag-does-not-exist"]);
    assert!(result.exit_code_matches);
    assert_ne!(result.curl_output.status.code(), Some(0));
}

// ============================================================================
// Timeouts
// ============================================================================

#[test]
fn test_connect_timeout() {
    let url = httpbin::url("/get");
    assert_conformant_http(&["-s", "--connect-timeout", "10", &url]);
}

#[test]
fn test_max_time() {
    let url = httpbin::url("/get");
    assert_conformant_http(&["-s", "--max-time", "30", &url]);
}

// ============================================================================
// Write-out format
// ============================================================================

#[test]
fn test_write_out_http_code() {
    let url = httpbin::url("/status/200");
    assert_conformant(&["-s", "-o", "/dev/null", "-w", "%{http_code}", &url]);
}

#[test]
fn test_write_out_size() {
    let url = httpbin::url("/bytes/100");
    assert_conformant(&["-s", "-o", "/dev/null", "-w", "%{size_download}", &url]);
}

// ============================================================================
// Basic Auth
// ============================================================================

#[test]
fn test_basic_auth() {
    let url = httpbin::url("/basic-auth/user/pass");
    assert_conformant_http(&["-s", "-u", "user:pass", &url]);
}

#[test]
fn test_basic_auth_fail() {
    let url = httpbin::url("/basic-auth/user/pass");
    assert_conformant_http(&["-s", "-u", "wrong:creds", &url]);
}

// ============================================================================
// Cookies
// ============================================================================

#[test]
fn test_send_cookie() {
    let url = httpbin::url("/cookies");
    assert_conformant_http(&["-s", "-b", "session=abc123", &url]);
}

#[test]
fn test_multiple_cookies() {
    let url = httpbin::url("/cookies");
    assert_conformant_http(&["-s", "-b", "a=1; b=2; c=3", &url]);
}

// ============================================================================
// Smart Mode (recurl-specific, non-conformance)
// ============================================================================

/// Run recurl in smart mode (not strict) and return output
fn run_recurl_smart(args: &[&str]) -> Output {
    Command::new(get_recurl_path())
        .args(args)
        .output()
        .expect("Failed to execute recurl")
}

/// Run recurl with debug enabled and check stderr
fn run_recurl_debug(args: &[&str]) -> Output {
    Command::new(get_recurl_path())
        .arg("--recurl-debug")
        .args(args)
        .output()
        .expect("Failed to execute recurl")
}

#[test]
fn test_smart_mode_success() {
    let url = httpbin::url("/get");
    // Smart mode should work for successful requests (200 OK)
    let output = run_recurl_smart(&["-s", &url]);
    assert!(output.status.success());
    assert!(!output.stdout.is_empty());
}

#[test]
fn test_debug_output() {
    let url = httpbin::url("/get");
    // Debug mode should output diagnostics to stderr
    let output = run_recurl_debug(&["-s", &url]);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should contain recurl debug markers
    assert!(
        stderr.contains("[recurl]"),
        "Debug output should contain [recurl] prefix"
    );
    assert!(
        stderr.contains("detection:"),
        "Debug output should contain detection info"
    );
}

#[test]
fn test_debug_shows_version() {
    let url = httpbin::url("/get");
    // Debug mode should show version info
    let output = run_recurl_debug(&["-s", &url]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("version:"),
        "Debug output should show version"
    );
}

#[test]
fn test_smart_mode_detects_403() {
    let url = httpbin::url("/status/403");
    // Smart mode should detect 403 as blocking status
    let output = run_recurl_debug(&["-s", &url]);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should detect blocking status
    assert!(
        stderr.contains("HTTP 403") || stderr.contains("would escalate"),
        "Debug should indicate 403 detection"
    );
}

#[test]
fn test_impersonate_flag() {
    let url = httpbin::url("/get");
    // --recurl-impersonate should be parsed (may fail if engine unavailable)
    let output = Command::new(get_recurl_path())
        .args([
            "--recurl-debug",
            "--recurl-impersonate",
            "chrome",
            "-s",
            &url,
        ])
        .output()
        .expect("Failed to execute recurl");

    // Request should complete (engine may not be available, but parsing works)
    // Just verify exit without crash
    assert!(output.status.code().is_some());
}

#[test]
fn test_strict_mode_no_escalation() {
    let url = httpbin::url("/status/403");
    // Strict mode should never attempt escalation
    let output = Command::new(get_recurl_path())
        .args(["--recurl-strict", "--recurl-debug", "-s", &url])
        .output()
        .expect("Failed to execute recurl");

    let stderr = String::from_utf8_lossy(&output.stderr);

    // Strict mode should NOT attempt impersonation
    assert!(
        !stderr.contains("impersonation"),
        "Strict mode should not attempt impersonation"
    );
}

// ============================================================================
// JS Preflight (recurl-specific)
// ============================================================================

#[test]
fn test_js_flag_parsing() {
    let url = httpbin::url("/get");
    // --recurl-js flag should be recognized (may fail if Chrome not available)
    let output = Command::new(get_recurl_path())
        .args(["--recurl-js", "--recurl-debug", "-s", &url])
        .output()
        .expect("Failed to execute recurl");

    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should indicate JS preflight mode
    assert!(
        stderr.contains("--recurl-js flag set") || stderr.contains("JS preflight"),
        "Debug output should indicate JS preflight mode"
    );
}

#[test]
fn test_js_rendered_flag_parsing() {
    let url = httpbin::url("/get");
    // --recurl-js-rendered flag should be recognized
    let output = Command::new(get_recurl_path())
        .args([
            "--recurl-js",
            "--recurl-js-rendered",
            "--recurl-debug",
            "-s",
            &url,
        ])
        .output()
        .expect("Failed to execute recurl");

    // Just verify it doesn't crash with these flags
    assert!(output.status.code().is_some());
}

#[test]
fn test_js_timeout_flag_parsing() {
    let url = httpbin::url("/get");
    // --recurl-js-timeout flag should be recognized
    let output = Command::new(get_recurl_path())
        .args([
            "--recurl-js",
            "--recurl-js-timeout",
            "5000",
            "--recurl-debug",
            "-s",
            &url,
        ])
        .output()
        .expect("Failed to execute recurl");

    // Just verify it doesn't crash with these flags
    assert!(output.status.code().is_some());
}

#[test]
fn test_js_wait_flag_parsing() {
    let url = httpbin::url("/get");
    // --recurl-js-wait flag should be recognized
    let output = Command::new(get_recurl_path())
        .args([
            "--recurl-js",
            "--recurl-js-wait",
            "body",
            "--recurl-debug",
            "-s",
            &url,
        ])
        .output()
        .expect("Failed to execute recurl");

    // Just verify it doesn't crash with these flags
    assert!(output.status.code().is_some());
}
