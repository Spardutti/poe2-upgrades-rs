use super::PobError;
use std::env::consts::{DLL_EXTENSION, EXE_SUFFIX};
use std::path::{Path, PathBuf};

/// Where the setup script put LuaJIT, PoB and lua-utf8, plus our bridge script.
#[derive(Debug)]
pub struct PobPaths {
    pub luajit: PathBuf,
    pub pob_root: PathBuf,
    pub lua_utf8: PathBuf,
    pub bridge: PathBuf,
}

impl PobPaths {
    /// The layout scripts/setup-pob.sh (or .ps1) makes under `<root>/vendor`, with the bridge at `<root>/lua`.
    pub fn in_project(root: &Path) -> Self {
        let vendor = root.join("vendor");
        Self {
            luajit: vendor.join(format!("luajit/src/luajit{EXE_SUFFIX}")),
            pob_root: vendor.join("PathOfBuilding-PoE2"),
            lua_utf8: vendor.join(format!("lua-utf8/lua-utf8.{DLL_EXTENSION}")),
            bridge: root.join("lua/bridge.lua"),
        }
    }

    /// A Windows install keeps PoB next to the exe; every other build reads the source tree.
    pub fn for_this_build() -> std::io::Result<Self> {
        if cfg!(all(windows, not(debug_assertions))) {
            let exe = std::env::current_exe()?;
            return Ok(Self::in_project(exe.parent().unwrap_or(Path::new(""))));
        }
        Ok(Self::in_project(Path::new(env!("CARGO_MANIFEST_DIR"))))
    }

    pub fn check(&self) -> Result<(), PobError> {
        let wrapper = self.pob_root.join("src/HeadlessWrapper.lua");
        [&self.luajit, &wrapper, &self.lua_utf8, &self.bridge]
            .into_iter()
            .find(|path| !path.exists())
            .map_or(Ok(()), |path| Err(PobError::Missing(path.clone())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_names_missing_luajit_first() {
        let result = PobPaths::in_project(Path::new("/nope")).check();

        let Err(PobError::Missing(path)) = result else {
            panic!("expected Missing, got {result:?}");
        };
        assert_eq!(path, Path::new("/nope/vendor/luajit/src/luajit"));
    }
}
