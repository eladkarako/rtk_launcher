use super::*;

#[test]
fn rtk_file_name_matches_platform() {
    let expected = if IS_WINDOWS { "rtk.exe" } else { "rtk" };
    assert_eq!(rtk_file_name(), expected);
}

#[test]
fn file_stem_strips_extension() {
    let path = Path::new("/opt/rtk_launchers/git.exe");
    assert_eq!(file_stem(path), Some(OsString::from("git")));
}

#[test]
fn file_stem_keeps_name_without_extension() {
    let path = Path::new("/opt/rtk_launchers/gradlew");
    assert_eq!(file_stem(path), Some(OsString::from("gradlew")));
}

#[test]
fn file_stem_is_none_for_empty_path() {
    assert_eq!(file_stem(Path::new("")), None);
}

#[test]
fn launcher_dir_returns_parent_folder() {
    let exe = Path::new("/opt/rtk_launchers/git");
    assert_eq!(
        launcher_dir(exe),
        Some(PathBuf::from("/opt/rtk_launchers"))
    );
}

#[test]
fn launcher_dir_is_none_for_empty_path() {
    assert_eq!(launcher_dir(Path::new("")), None);
}

#[test]
fn rtk_path_ends_with_parent_and_binary_name() {
    let rtk = rtk_path(Path::new("/opt/rtk_launchers"));
    assert!(rtk.ends_with(Path::new("..").join(rtk_file_name())));
}

#[test]
fn rtk_path_starts_in_launcher_dir() {
    let rtk = rtk_path(Path::new("/opt/rtk_launchers"));
    assert!(rtk.starts_with("/opt/rtk_launchers"));
}

#[test]
fn rtk_path_uses_one_level_up() {
    let rtk = rtk_path(Path::new("/opt/rtk_launchers"));
    assert_eq!(
        rtk.parent(),
        Some(Path::new("/opt/rtk_launchers/.."))
    );
}

#[test]
fn build_child_args_puts_stem_first() {
    let args = build_child_args(
        OsStr::new("git"),
        vec![OsString::from("status")],
    );
    assert_eq!(args[0], OsString::from("git"));
}

#[test]
fn build_child_args_appends_original_args_in_order() {
    let args = build_child_args(
        OsStr::new("git"),
        vec![
            OsString::from("commit"),
            OsString::from("-m"),
            OsString::from("msg"),
        ],
    );
    assert_eq!(
        args,
        vec![
            OsString::from("git"),
            OsString::from("commit"),
            OsString::from("-m"),
            OsString::from("msg"),
        ]
    );
}

#[test]
fn build_child_args_with_no_args_contains_only_stem() {
    let args = build_child_args(
        OsStr::new("gradlew"),
        Vec::<OsString>::new(),
    );
    assert_eq!(args, vec![OsString::from("gradlew")]);
}

#[test]
fn build_child_args_preserves_spaces_and_empty_args() {
    let args = build_child_args(
        OsStr::new("git"),
        vec![OsString::from("log --oneline"), OsString::from("")],
    );
    assert_eq!(args[1], OsString::from("log --oneline"));
    assert_eq!(args[2], OsString::from(""));
}

#[test]
fn normalize_windows_trims_trailing_backslash_and_lowercases() {
    assert_eq!(normalize_dir(r"C:\Tools\", true), r"c:\tools");
}

#[test]
fn normalize_windows_removes_surrounding_quotes() {
    assert_eq!(normalize_dir(r#""C:\Tools""#, true), r"c:\tools");
}

#[test]
fn normalize_windows_converts_forward_slashes() {
    assert_eq!(normalize_dir("C:/Tools/bin", true), r"c:\tools\bin");
}

#[test]
fn normalize_unix_keeps_case_and_forward_slashes() {
    assert_eq!(
        normalize_dir("/opt/Tools/bin", false),
        "/opt/Tools/bin"
    );
}

#[test]
fn normalize_unix_trims_trailing_slash() {
    assert_eq!(
        normalize_dir("/opt/rtk_launchers/", false),
        "/opt/rtk_launchers"
    );
}

#[test]
fn normalize_unix_keeps_root() {
    assert_eq!(normalize_dir("/", false), "/");
}

#[test]
fn filter_windows_removes_matching_entry() {
    let out = filter_path(
        OsStr::new(r"C:\a;C:\rtk_launchers;C:\b"),
        Path::new(r"C:\rtk_launchers"),
        true,
    );
    assert_eq!(out, OsString::from(r"C:\a;C:\b"));
}

#[test]
fn filter_windows_matches_case_insensitively() {
    let out = filter_path(
        OsStr::new(r"C:\a;c:\RTK_LAUNCHERS;C:\b"),
        Path::new(r"C:\rtk_launchers"),
        true,
    );
    assert_eq!(out, OsString::from(r"C:\a;C:\b"));
}

#[test]
fn filter_windows_matches_trailing_backslash_and_forward_slashes() {
    let out = filter_path(
        OsStr::new(r"C:\rtk_launchers\;C:\x"),
        Path::new("c:/rtk_launchers"),
        true,
    );
    assert_eq!(out, OsString::from(r"C:\x"));
}

#[test]
fn filter_windows_matches_quoted_entry() {
    let out = filter_path(
        OsStr::new(r#""C:\rtk_launchers";C:\x"#),
        Path::new(r"C:\rtk_launchers"),
        true,
    );
    assert_eq!(out, OsString::from(r"C:\x"));
}

#[test]
fn filter_windows_keeps_order_of_other_entries() {
    let out = filter_path(
        OsStr::new(r"C:\first;C:\rtk_launchers;C:\second;C:\third"),
        Path::new(r"C:\rtk_launchers"),
        true,
    );
    assert_eq!(out, OsString::from(r"C:\first;C:\second;C:\third"));
}

#[test]
fn filter_windows_leaves_unmatched_path_unchanged() {
    let original = r"C:\a;C:\b";
    let out = filter_path(
        OsStr::new(original),
        Path::new(r"C:\rtk_launchers"),
        true,
    );
    assert_eq!(out, OsString::from(original));
}

#[test]
fn filter_unix_removes_matching_entry_with_colon_separator() {
    let out = filter_path(
        OsStr::new("/usr/bin:/opt/rtk_launchers:/bin"),
        Path::new("/opt/rtk_launchers"),
        false,
    );
    assert_eq!(out, OsString::from("/usr/bin:/bin"));
}

#[test]
fn filter_unix_does_not_split_on_semicolon() {
    let out = filter_path(
        OsStr::new("/a;b:/opt/rtk_launchers"),
        Path::new("/opt/rtk_launchers"),
        false,
    );
    assert_eq!(out, OsString::from("/a;b"));
}

#[test]
fn filter_unix_is_case_sensitive() {
    let original = "/opt/RTK_launchers:/x";
    let out = filter_path(
        OsStr::new(original),
        Path::new("/opt/rtk_launchers"),
        false,
    );
    assert_eq!(out, OsString::from(original));
}

#[test]
fn filter_unix_matches_trailing_slash() {
    let out = filter_path(
        OsStr::new("/opt/rtk_launchers/:/x"),
        Path::new("/opt/rtk_launchers"),
        false,
    );
    assert_eq!(out, OsString::from("/x"));
}

#[test]
fn filter_unix_keeps_empty_entries() {
    let out = filter_path(
        OsStr::new("/a::/opt/rtk_launchers"),
        Path::new("/opt/rtk_launchers"),
        false,
    );
    assert_eq!(out, OsString::from("/a:"));
}

#[test]
fn filter_handles_empty_path() {
    let out = filter_path(
        OsStr::new(""),
        Path::new("/opt/rtk_launchers"),
        false,
    );
    assert_eq!(out, OsString::from(""));
}

#[test]
fn exit_code_passes_child_code_through() {
    assert_eq!(exit_code_from(Some(0), None), 0);
    assert_eq!(exit_code_from(Some(42), None), 42);
    assert_eq!(exit_code_from(Some(-1), None), -1);
}

#[test]
fn exit_code_for_signal_is_128_plus_signal() {
    assert_eq!(exit_code_from(None, Some(9)), 137);
}

#[test]
fn exit_code_defaults_to_one_without_code_or_signal() {
    assert_eq!(
        exit_code_from(None, None),
        DEFAULT_FAILURE_EXIT_CODE
    );
}

#[test]
fn not_found_exit_code_is_127() {
    assert_eq!(NOT_FOUND_EXIT_CODE, 127);
}
