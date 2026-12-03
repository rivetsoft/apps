//! Where a Rivet's computer runs. A [Provider] makes computers, starts and stops them, runs
//! programs in them and removes them: [crate::Local] does it with Podman or Docker on this
//! machine, and [crate::fake::Fake] keeps them in memory for tests. [crate::Computer] is one
//! Rivet's computer at a provider, and the only thing the rest of Rivet talks to.
//!
//! A computer carries two tags, the server that made it and its Rivet, so a server can list
//! its own computers at a provider and remove the ones whose Rivets are gone. A desktop's
//! computers carry no server.

use std::fmt::Debug;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::Duration;

use crate::{Ran, Settings, State};

/// What a computer is made from: whose it is, and its settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spec {
    /// The server that owns it. Empty on a desktop.
    pub server: String,
    pub rivet: String,
    pub settings: Settings,
}

/// The computer [Provider::create] made or found: the provider's id for it, and whether it runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    pub id: String,
    pub state: State,
}

/// A computer at a provider that carries a server's tag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tagged {
    pub id: String,
    pub rivet: String,
    pub state: State,
}

const NOT_HERE: &str = "That isn't available for this computer yet.";

pub trait Provider: Debug + Send + Sync {
    /// The provider's name, for a sentence: "Podman".
    fn name(&self) -> &'static str;

    /// The id a computer for `spec` has or would have, for a provider that names its computers
    /// itself. None when the id comes back from [Provider::create] and has to be kept.
    fn id_for(&self, _spec: &Spec) -> Option<String> {
        None
    }

    /// Makes the computer for this server and Rivet, or finds the one already there, so asking
    /// twice never makes two. One made from other settings is made again from these, keeping
    /// its home folder.
    fn create(&self, spec: &Spec) -> Result<Made, String>;

    fn start(&self, id: &str) -> Result<(), String>;

    /// Stops the computer. Its files and what was installed stay.
    fn stop(&self, id: &str) -> Result<(), String>;

    fn status(&self, id: &str) -> State;

    /// Runs a program in a running computer, in its home folder, with `input` on its standard
    /// input and `env` set for that one program, and stops it after `limit`. A provider never
    /// puts a value of `env` on a command line.
    fn exec(&self, id: &str, argv: &[&str], input: Option<&[u8]>, env: &[(String, String)], limit: Duration) -> Result<Ran, String>;

    /// A text file's content, as what reading it printed.
    fn read_file(&self, id: &str, path: &str, limit: Duration) -> Result<Ran, String> {
        self.exec(id, &["cat", "--", path], None, &[], limit)
    }

    /// Writes a file, making its folders and replacing it if it's there.
    fn write_file(&self, id: &str, path: &str, content: &[u8], limit: Duration) -> Result<Ran, String> {
        self.exec(id, &["sh", "-c", r#"mkdir -p -- "$(dirname -- "$1")" && cat > "$1""#, "sh", path], Some(content), &[], limit)
    }

    /// Removes the computer and its home folder.
    fn delete(&self, id: &str) -> Result<(), String>;

    /// Every computer here that carries this server's tag, running or not.
    fn list_tagged(&self, server: &str) -> Result<Vec<Tagged>, String>;

    /// Starts a program in a running computer with its standard input and output piped, to run
    /// until it ends or the child is stopped, as a tool server does.
    fn spawn(&self, _id: &str, _argv: &[&str], _env: &[(String, String)]) -> Result<Child, String> {
        Err(NOT_HERE.into())
    }

    /// A login shell in the computer, for a terminal: the program and its arguments. Empty
    /// when this machine can't open one.
    fn shell_command(&self, _id: &str) -> Vec<String> {
        Vec::new()
    }

    /// Copies `file`, a path under the home folder, to `to` on this machine, running or not.
    fn copy_out(&self, _id: &str, _file: &str, _to: &Path) -> Result<(), String> {
        Err(NOT_HERE.into())
    }

    /// Where the home folder is on this machine, when it is.
    fn home_on_disk(&self, _id: &str) -> Option<PathBuf> {
        None
    }
}
