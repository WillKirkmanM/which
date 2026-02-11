use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

fn main() {
    // 1. Parse command line arguments
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: which <command>");
        process::exit(1);
    }
    let command_name = &args[1];

    // 2. Locate the command
    match find_command(command_name) {
        Some(path) => println!("{}", path.display()),
        None => {
            eprintln!("{} not found", command_name);
            process::exit(1);
        }
    }
}

fn find_command(command_name: &str) -> Option<PathBuf> {
    // If the command contains a path separator, check if it exists directly
    if command_name.contains(std::path::MAIN_SEPARATOR) {
        let path = PathBuf::from(command_name);
        if is_executable(&path) {
            return Some(path);
        }
        return None;
    }

    // 3. Get PATH environment variable
    let path_var = env::var_os("PATH")?;

    // 4. Split PATH and check each directory
    for path_str in env::split_paths(&path_var) {
        let potential_path = path_str.join(command_name);

        // Check exact match first
        if is_executable(&potential_path) {
            return Some(potential_path);
        }

        // 5. Handle Windows executable extensions (.exe, .cmd, etc.)
        #[cfg(windows)]
        {
            if let Some(path) = check_windows_extensions(&potential_path) {
                return Some(path);
            }
        }
    }

    None
}

fn is_executable(path: &Path) -> bool {
    // Check if metadata exists and is a file
    match fs::metadata(path) {
        Ok(metadata) => {
            if !metadata.is_file() {
                return false;
            }

            #[cfg(unix)]
            {
                // On Unix, check the executable bit (0o111)
                return metadata.permissions().mode() & 0o111 != 0;
            }

            #[cfg(windows)]
            {
                // On Windows, checking existence is usually enough for this logic,
                // but checking extensions is the critical part handled separately.
                true
            }
        }
        Err(_) => false,
    }
}

#[cfg(windows)]
fn check_windows_extensions(base_path: &Path) -> Option<PathBuf> {
    // Common Windows executable extensions
    // Ideally, this should read the PATHEXT environment variable
    let extensions = [".exe", ".cmd", ".bat", ".com"];

    for ext in extensions.iter() {
        // Create a new path with the extension appended
        // Note: set_extension replaces the extension, so we need to append to the string
        let mut path_string = base_path.as_os_str().to_owned();
        path_string.push(ext);
        let path_with_ext = PathBuf::from(path_string);

        if is_executable(&path_with_ext) {
            return Some(path_with_ext);
        }
    }
    None
}
