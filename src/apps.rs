//! Finding, launching, raising and hiding applications.

use block2::RcBlock;
use objc2_app_kit::{NSRunningApplication, NSWorkspace, NSWorkspaceOpenConfiguration};
use objc2_foundation::{NSBundle, NSError, NSString, NSURL};
use std::path::{Path, PathBuf};

const APP_DIRS: [&str; 6] = [
    "/Applications",
    "~/Applications",
    "/Applications/Utilities",
    "/System/Applications",
    "/System/Applications/Utilities",
    "/System/Library/CoreServices", // Finder
];

pub struct App {
    path: PathBuf,
    bundle_id: Option<String>,
}

impl App {
    /// `name` is an app name ("Slack") or a path to an .app bundle.
    pub fn find(name: &str) -> Result<Self, String> {
        let path = if name.contains('/') {
            Some(expand_home(name)).filter(|p| p.is_dir())
        } else {
            let file = format!("{}.app", name.strip_suffix(".app").unwrap_or(name));
            APP_DIRS
                .iter()
                .map(|dir| expand_home(dir).join(&file))
                .find(|p| p.is_dir())
        }
        .ok_or_else(|| format!("app \"{name}\" not found"))?;

        let bundle_id = NSBundle::bundleWithURL(&file_url(&path))
            .and_then(|b| b.bundleIdentifier())
            .map(|id| id.to_string());
        Ok(App { path, bundle_id })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Hides the app if it is in front and `hide_if_active` is set; otherwise
    /// launches it or brings it to the front.
    pub fn toggle(&self, hide_if_active: bool) {
        let workspace = NSWorkspace::sharedWorkspace();
        if hide_if_active
            && let Some(front) = workspace.frontmostApplication()
            && self.is(&front)
        {
            front.hide();
            return;
        }

        // Opening a running app raises it, like clicking its Dock icon. Unlike
        // NSRunningApplication's activate, this works from a background process.
        let config = NSWorkspaceOpenConfiguration::configuration();
        config.setActivates(true);
        let path = self.path.display().to_string();
        let done = RcBlock::new(move |_: *mut NSRunningApplication, error: *mut NSError| {
            if let Some(error) = unsafe { error.as_ref() } {
                eprintln!(
                    "aptivate: cannot open {path}: {}",
                    error.localizedDescription()
                );
            }
        });
        workspace.openApplicationAtURL_configuration_completionHandler(
            &file_url(&self.path),
            &config,
            Some(&done),
        );
    }

    fn is(&self, running: &NSRunningApplication) -> bool {
        match (&self.bundle_id, running.bundleIdentifier()) {
            (Some(ours), Some(theirs)) => *ours == theirs.to_string(),
            _ => running
                .bundleURL()
                .and_then(|url| url.path())
                .is_some_and(|p| Path::new(&p.to_string()) == self.path),
        }
    }
}

fn file_url(path: &Path) -> objc2::rc::Retained<NSURL> {
    NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()))
}

fn expand_home(path: &str) -> PathBuf {
    match (path.strip_prefix("~/"), std::env::home_dir()) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(path),
    }
}
