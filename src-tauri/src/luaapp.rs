//! A CSP Lua app of Pit Box's, linked into the game for one session: the
//! thumbnail shot (GRILLE§7.1) and the referee of a championship (DISC§6).
//!
//! **Nothing of the game is written.** The app's files are written under Pit
//! Box's own data (`<data>/<source_parent>/<id>`) and reach `apps/lua/<id>`
//! through a junction, removed after the session and by a sweep at start-up.
//! A real folder of that name, or a user app of the same id linked by the Apps
//! screen, is never touched. The app reads its job from, and writes to,
//! `Documents\Assetto Corsa\<id>`, the folder a Lua app may write to.

use std::path::{Path, PathBuf};

pub struct LuaApp {
    /// Folder name in `apps/lua` and in `Documents\Assetto Corsa`.
    pub id: &'static str,
    /// The folder of Pit Box's data the files are written under: what tells
    /// our junction from another.
    pub source_parent: &'static str,
    /// The app's files, name and content, shipped in the binary.
    pub files: &'static [(&'static str, &'static str)],
    /// The error key when the place is taken by something not ours.
    pub taken: &'static str,
}

impl LuaApp {
    pub fn link(&self, ac: &Path) -> PathBuf {
        ac.join("apps").join("lua").join(self.id)
    }

    /// The app's working folder in `Documents\Assetto Corsa`.
    pub fn work(&self, ac_documents: &Path) -> PathBuf {
        ac_documents.join(self.id)
    }

    fn is_ours(&self, link: &Path) -> bool {
        crate::activation::is_junction(link)
            && std::fs::read_link(link)
                .is_ok_and(|target| target.ends_with(Path::new(self.source_parent).join(self.id)))
    }

    /// Writes the app's files and links them into `apps/lua`.
    ///
    /// The files are rewritten every time, so the game always runs the app of
    /// this version of Pit Box. A junction of ours already there, from an
    /// interrupted session, is replaced; anything else of that name is
    /// refused, never touched.
    pub fn install(&self, ac: &Path, source: &Path) -> Result<(), String> {
        std::fs::create_dir_all(source).map_err(|e| format!("{} : {e}", source.display()))?;
        for (name, text) in self.files {
            let file = source.join(name);
            std::fs::write(&file, text).map_err(|e| format!("{} : {e}", file.display()))?;
        }
        let link = self.link(ac);
        if self.is_ours(&link) {
            crate::activation::remove_junction(&link)?;
        } else if link.exists() || crate::activation::is_junction(&link) {
            return Err(self.taken.into());
        }
        if let Some(parent) = link.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{} : {e}", parent.display()))?;
        }
        crate::activation::create_junction(&link, source)
    }

    /// Removes the app's junction and its job, so the app stays idle if the
    /// game is started by hand afterwards. Best-effort and logged: it runs on
    /// every exit path of a session, and again at start-up.
    pub fn uninstall(&self, ac: &Path, ac_documents: &Path) {
        let link = self.link(ac);
        if self.is_ours(&link) {
            if let Err(e) = crate::activation::remove_junction(&link) {
                log::warn!("{}: junction {} left in place ({e})", self.id, link.display());
            }
        }
        let job = self.work(ac_documents).join("job.json");
        if let Err(e) = std::fs::remove_file(&job) {
            if e.kind() != std::io::ErrorKind::NotFound {
                log::warn!("{}: job {} left in place ({e})", self.id, job.display());
            }
        }
    }

    /// Start-up safety net: a session cut short by Pit Box closing leaves the
    /// app linked. Only our junction goes.
    pub fn sweep(&self, ac: &Path) {
        if let Some(docs) = crate::media::documents_ac_dir() {
            self.uninstall(ac, &docs);
        }
    }
}
