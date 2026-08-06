use super::*;
use crate::terminal::{model::secrets::regexes::FIREBASE_AUTH_DOMAIN, shell::ShellType};

#[test]
fn test_create_redacted_grep_error_event() {
    crate::terminal::model::set_user_and_enterprise_secret_regexes(
        [&regex::Regex::new(FIREBASE_AUTH_DOMAIN).expect("Should be able to construct regex")],
        std::iter::empty(), // No enterprise secrets
    );

    // Create input with a known secret pattern (Firebase domain)
    let queries = vec![
        "normal query".to_string(),
        "query with warp-server-staging.firebaseapp.com secret".to_string(),
    ];
    let path = "path/to/file/with/warp-server-staging.firebaseapp.com/secret".to_string();
    let shell_type = Some(ShellType::Bash);
    let working_directory = Some("/users/test/warp-server-staging.firebaseapp.com".to_string());
    let absolute_path =
        "/absolute/path/with/warp-server-staging.firebaseapp.com/secret".to_string();
    let error = GrepError::new("Error message".to_string())
        .with_command("grep warp-server-staging.firebaseapp.com".to_string())
        .with_output("Output with warp-server-staging.firebaseapp.com".to_string());

    // Call the function with the test inputs
    let event = create_redacted_grep_error_event(
        true,
        None,
        queries.clone(),
        path.clone(),
        shell_type,
        working_directory.clone(),
        absolute_path.clone(),
        error,
    );

    // Verify the telemetry event has redacted secrets
    if let TelemetryEvent::GrepToolFailed {
        queries: Some(redacted_queries),
        path: Some(redacted_path),
        shell_type: _,
        working_directory: Some(redacted_working_directory),
        absolute_path: Some(redacted_absolute_path),
        command: Some(redacted_command),
        output: Some(redacted_output),
        error: _,
        server_output_id: _,
    } = event
    {
        // Verify secrets are redacted from all relevant fields
        assert_eq!(redacted_queries.len(), 2);
        assert_eq!(redacted_queries[0], "normal query");
        assert!(!redacted_queries[1].contains("warp-server-staging.firebaseapp.com"));
        assert!(redacted_queries[1].contains("*****"));

        assert!(!redacted_path.contains("warp-server-staging.firebaseapp.com"));
        assert!(redacted_path.contains("*****"));

        assert!(!redacted_working_directory.contains("warp-server-staging.firebaseapp.com"));
        assert!(redacted_working_directory.contains("*****"));

        assert!(!redacted_absolute_path.contains("warp-server-staging.firebaseapp.com"));
        assert!(redacted_absolute_path.contains("*****"));

        assert!(!redacted_command.contains("warp-server-staging.firebaseapp.com"));
        assert!(redacted_command.contains("*****"));

        assert!(!redacted_output.contains("warp-server-staging.firebaseapp.com"));
        assert!(redacted_output.contains("*****"));
    } else {
        panic!("Expected GrepToolFailed event");
    }
}

#[test]
fn test_grep_command_escaping() {
    use warp_util::path::ShellFamily;

    // Test query containing metacharacters that must be escaped
    let query_with_metachars = "hello; rm -rf /; #";
    let target_path = "some file path/with spaces/& etc";

    // Test POSIX escaping behavior
    let posix = ShellFamily::Posix;
    let posix_escaped_query = posix.shell_escape(query_with_metachars);
    let posix_escaped_path = posix.shell_escape(target_path);

    // Verify spaces, semicolons, and other shell-sensitive chars are escaped correctly
    assert!(posix_escaped_query.contains("\\;"));
    assert!(posix_escaped_query.contains("\\ "));
    assert!(posix_escaped_path.contains("\\ "));
    assert!(posix_escaped_path.contains("\\&"));

    // Test PowerShell escaping behavior
    let powershell = ShellFamily::PowerShell;
    let powershell_escaped_query = powershell.shell_escape(query_with_metachars);
    let powershell_escaped_path = powershell.shell_escape(target_path);

    // Verify backticks are used as escape characters in PowerShell
    assert!(powershell_escaped_query.contains("`;"));
    assert!(powershell_escaped_query.contains("` "));
    assert!(powershell_escaped_path.contains("` "));
    assert!(powershell_escaped_path.contains("`&"));
}
