// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Destination observation at the existing filesystem primitives.

use super::{Counter, StageDescriptor as Stage, StageMode as Mode, add};
use std::io;
use std::path::Path;
use superloop_file_publication::{PublicationChange, PublicationMode};

/// Validate before creating directories as well as before opening a file.
/// Inspect existing prefixes so a missing leaf cannot conceal a linked parent.
/// The root itself is selected by the caller.
pub(crate) fn project_path(root: &Path, path: &Path) -> io::Result<()> {
    let relative = path.strip_prefix(root).map_err(|_| outside(path))?;
    let mut prefix = root.to_owned();
    for component in relative.components() {
        match component {
            std::path::Component::Normal(name) if !name.eq_ignore_ascii_case(".git") => {
                prefix.push(name);
            }
            std::path::Component::CurDir => continue,
            _ => return Err(outside(relative)),
        }
        match prefix.symlink_metadata() {
            Ok(meta) if meta.is_symlink() => {
                return Err(io::Error::other(format!(
                    "{} contains a symbolic link at {}. Replace the link with a regular file or directory inside the project.",
                    relative.display(),
                    prefix.strip_prefix(root).unwrap_or(relative).display()
                )));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
            Ok(_) => {}
        }
    }
    Ok(())
}

fn outside(path: &Path) -> io::Error {
    io::Error::other(format!(
        "{} leaves the project. Use a relative path inside the project.",
        path.display()
    ))
}

/// Project inputs may share bytes through an internal alias.
pub(crate) fn read_path(root: &Path, path: &Path) -> io::Result<std::path::PathBuf> {
    let relative = path.strip_prefix(root).map_err(|_| outside(path))?;
    if relative.components().any(|part| {
        matches!(part, std::path::Component::ParentDir)
            || part.as_os_str().eq_ignore_ascii_case(".git")
    }) {
        return Err(outside(relative));
    }
    let base = root.canonicalize()?;
    // A missing leaf cannot settle whether an existing parent escapes.
    // Stop at the first directory entry, including a dangling link.
    let mut existing = path;
    let mut missing = None;
    while existing != root
        && let Err(error) = existing.symlink_metadata()
        && error.kind() == io::ErrorKind::NotFound
    {
        missing = Some(error);
        existing = existing.parent().ok_or_else(|| outside(relative))?;
    }
    let resolved = existing.canonicalize().map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            io::Error::other(format!("{} contains a dangling link. Replace the link with a file or directory inside the project.", relative.display()))
        } else {
            error
        }
    })?;
    if resolved.strip_prefix(base).is_ok_and(|suffix| {
        !suffix
            .components()
            .any(|part| part.as_os_str().eq_ignore_ascii_case(".git"))
    }) {
        return missing.map_or(Ok(resolved), Err);
    }
    Err(io::Error::other(format!(
        "{} resolves outside the project or into Git metadata. Replace the link with a regular file or directory inside the project.",
        relative.display()
    )))
}

/// Check the resolved target before opening it. A stable checkout lets us
/// inspect a named pipe without waiting for a writer.
pub(crate) fn regular_file(path: &Path) -> io::Result<&Path> {
    let kind = path.metadata()?.file_type();
    if kind.is_file() {
        return Ok(path);
    }

    let actual = if kind.is_dir() {
        "a directory"
    } else {
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileTypeExt;
            if kind.is_fifo() {
                "a named pipe"
            } else if kind.is_socket() {
                "a socket"
            } else {
                "a device"
            }
        }
        #[cfg(not(unix))]
        {
            "a special file"
        }
    };
    Err(io::Error::other(format!(
        "found {actual}. Choose a regular file or remove the path from the selection"
    )))
}

pub(crate) fn read_file(root: &Path, path: &Path) -> io::Result<std::path::PathBuf> {
    let resolved = read_path(root, path)?;
    regular_file(&resolved)?;

    Ok(resolved)
}

pub(crate) fn read_text(root: &Path, path: &Path) -> io::Result<String> {
    std::fs::read_to_string(read_file(root, path)?)
}

/// Keep complete, unchanged lines at both edges verbatim. Compare the
/// newline too, so adding a final newline still counts as a change.
#[must_use]
pub fn render(original: &str, proposed: &str) -> String {
    let before = crate::fmt::lf_view(original);
    if before == proposed {
        return original.to_owned();
    }
    let mut old = original.split_inclusive('\n');
    let mut new = proposed.split_inclusive('\n');
    let mut prefix = 0;
    let mut suffix = 0;
    let same = |line: &str, next: &str| {
        line == next
            || line
                .strip_suffix("\r\n")
                .is_some_and(|body| Some(body) == next.strip_suffix('\n'))
    };
    let mut middle = proposed;
    while let (Some(line), Some(next)) = (old.clone().next(), new.clone().next()) {
        if !same(line, next) {
            break;
        }
        prefix += line.len();
        middle = &middle[next.len()..];
        let _ = old.next();
        let _ = new.next();
    }
    for (line, next) in old.rev().zip(new.rev()) {
        if !same(line, next) {
            break;
        }
        suffix += line.len();
        middle = &middle[..middle.len() - next.len()];
    }
    let ending = if original
        .split_once('\n')
        .is_some_and(|(first, _)| first.ends_with('\r'))
    {
        "\r\n"
    } else {
        "\n"
    };

    format!(
        "{}{}{}",
        &original[..prefix],
        middle.replace('\n', ending),
        &original[original.len() - suffix..]
    )
}

pub(crate) fn write_project(
    root: &Path,
    path: &Path,
    original: Option<&str>,
    proposed: &str,
) -> io::Result<()> {
    project_path(root, path)?;
    let rendered = render(original.unwrap_or_default(), proposed);
    if Some(rendered.as_str()) == original {
        return Ok(());
    }

    write_with_recovery(path, original, &rendered)
}

/// On failure, try once to put existing text back. Verify the bytes before reporting recovery.
pub(crate) fn write_with_recovery(
    path: &Path,
    original: Option<&str>,
    rendered: &str,
) -> io::Result<()> {
    use io::Write;
    let Err(error) = write(path, rendered) else {
        return Ok(());
    };
    let Some(text) = original else {
        return Err(io::Error::other(
            if path
                .symlink_metadata()
                .is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
            {
                format!("could not be created. {error}. Check access to its folder and free space.")
            } else {
                format!(
                    "this new file may be incomplete. Writing failed ({error}). Delete it and run the command again."
                )
            },
        ));
    };
    let intact = || std::fs::read(path).is_ok_and(|bytes| bytes == text.as_bytes());
    let state = if intact() {
        "The file was not changed."
    } else {
        let _stage = crate::observation_span!("publication.destination.write").entered();
        let restored = std::fs::File::options()
            .write(true)
            .truncate(false)
            .open(path)
            .and_then(|mut file| {
                file.write_all(text.as_bytes())?;
                file.set_len(text.len() as u64)
            });
        if restored.is_ok() {
            add(Counter::DestinationsWritten, 1);
            add(Counter::BytesWritten, text.len() as u64);
        }
        if !intact() {
            return Err(io::Error::other(format!(
                "this file may be incomplete. Writing failed ({error}), and the original text could not be put back. Compare it with your last good copy before you continue."
            )));
        }
        "The original text was put back."
    };
    Err(io::Error::other(format!(
        "could not be written. {error}. {state} Check write access and free space."
    )))
}

/// A missing referent does not make an existing link a bootstrap destination.
#[must_use]
pub fn absent(path: &Path, error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound
        && path
            .symlink_metadata()
            .is_err_and(|cause| cause.kind() == io::ErrorKind::NotFound)
}

/// Provisional destination stages for integration into command profiles.
pub const STAGES: &[Stage] = &[
    Stage::new("publication.destination.write", Mode::Publish)
        .with_counters(&[Counter::DestinationsWritten, Counter::BytesWritten]),
    Stage::new("publication.destination.publish_file", Mode::Publish).with_counters(&[
        Counter::DestinationsCompared,
        Counter::DestinationsWritten,
        Counter::BytesWritten,
        Counter::DestinationModeRepairs,
    ]),
    Stage::new("publication.stamp", Mode::Publish),
];

/// Crate publication adapter; not public API.
/// Write through the existing filesystem primitive.
/// `destinations_written` counts successful `fs::write` calls and
/// `bytes_written` counts the bytes passed to each successful call. This
/// includes staging writes, such as the control writer's staging file.
/// Neither count promises final destination persistence or atomicity.
///
/// # Errors
/// Returns the filesystem primitive's error unchanged.
#[doc(hidden)]
pub fn write<P, C>(path: P, contents: C) -> io::Result<()>
where
    P: AsRef<Path>,
    C: AsRef<[u8]>,
{
    let _stage = crate::observation_span!("publication.destination.write").entered();
    let length = u64::try_from(contents.as_ref().len()).unwrap_or(u64::MAX);
    let result = std::fs::write(path, contents);
    if result.is_ok() {
        add(Counter::DestinationsWritten, 1);
        add(Counter::BytesWritten, length);
    }
    result
}

/// Crate publication adapter; not public API.
/// Publish through the existing file publication primitive.
///
/// # Errors
/// Returns the publication primitive's error unchanged.
#[doc(hidden)]
pub fn publish_file(
    path: &Path,
    bytes: &[u8],
    mode: PublicationMode,
) -> io::Result<PublicationChange> {
    let _stage = crate::observation_span!("publication.destination.publish_file").entered();
    let result = superloop_file_publication::publish_file(path, bytes, mode);
    if let Ok(change) = &result {
        add(Counter::DestinationsCompared, 1);
        if change.bytes_changed {
            add(Counter::DestinationsWritten, 1);
            add(
                Counter::BytesWritten,
                u64::try_from(bytes.len()).unwrap_or(u64::MAX),
            );
        }
        if change.mode_changed {
            add(Counter::DestinationModeRepairs, 1);
        }
    }
    result
}

/// The shared publisher sets 0644. Stage privately until the register's group is in place.
pub(crate) fn replace_register(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    #[cfg(unix)]
    use std::os::unix::fs::{MetadataExt, PermissionsExt, fchown};
    let _stage = crate::observation_span!("publication.destination.write").entered();
    let name = path.display();
    let folder = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let old = match path.symlink_metadata() {
        Ok(meta) if meta.is_symlink() => {
            return Err(format!(
                "{name}: this is a symbolic link. Give the path of a regular file."
            ));
        }
        Ok(meta) if !meta.is_file() => {
            return Err(format!(
                "{name}: this is not a regular file. Give the path of a regular file."
            ));
        }
        Ok(meta) => {
            std::fs::File::options()
                .write(true)
                .open(path)
                .map_err(|error| {
                    format!(
                        "{name}: the existing file cannot be written. {error}. \
                         Change its permissions or choose another path."
                    )
                })?;
            Some(meta)
        }
        Err(error) if error.kind() == io::ErrorKind::NotADirectory => {
            return Err(format!(
                "{name}: part of this path is a file where a folder is needed. Give a file name in an existing folder."
            ));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if matches!(folder.try_exists(), Ok(false)) {
                return Err(format!(
                    "{name}: the folder {} does not exist. Create it or correct the path.",
                    folder.display()
                ));
            }
            None
        }
        Err(error) => {
            return Err(format!(
                "{name}: could not be inspected. {error}. Check access to the folder it is in."
            ));
        }
    };
    let publish = || -> io::Result<()> {
        let mut builder = tempfile::Builder::new();
        builder.prefix(".publication-staged-");
        #[cfg(unix)]
        builder.permissions(std::fs::Permissions::from_mode(if old.is_some() {
            0o600
        } else {
            0o666
        }));
        // The builder appends " at path " and the name of a discarded file.
        let staged = builder.tempfile_in(folder).map_err(|error| {
            let text = error.to_string();
            io::Error::other(text.split(" at path ").next().unwrap_or(&text).to_owned())
        })?;
        staged.as_file().write_all(bytes)?;
        #[cfg(unix)]
        if let Some(meta) = &old {
            let file = staged.as_file();
            if fchown(file, Some(meta.uid()), Some(meta.gid())).is_err() {
                fchown(file, None, Some(meta.gid())).map_err(|error| {
                    io::Error::other(format!("its group could not be kept ({error})"))
                })?;
            }
            file.set_permissions(std::fs::Permissions::from_mode(meta.mode() & 0o777))?;
        }
        staged.as_file().sync_all()?;
        staged.persist(path).map_err(|error| error.error)?;
        Ok(())
    };
    publish().map_err(|error| {
        let state = if old.is_some() {
            format!("could not be replaced. {error}. The previous file is unchanged.")
        } else {
            format!("could not be written. {error}. No file was written.")
        };
        format!("{name}: {state} Check free space and access to its folder.")
    })?;
    add(Counter::DestinationsWritten, 1);
    add(
        Counter::BytesWritten,
        u64::try_from(bytes.len()).unwrap_or(u64::MAX),
    );
    Ok(())
}
