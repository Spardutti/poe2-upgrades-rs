use super::PobError;
use std::path::{Path, PathBuf};

/// Where the setup script put LuaJIT, PoB and lua-utf8, plus our bridge script.
#[derive(Debug, Clone)]
pub struct PobPaths {
    pub luajit: PathBuf,
    pub pob_root: PathBuf,
    pub lua_utf8: PathBuf,
    pub bridge: PathBuf,
}

impl PobPaths {
    /// The layout scripts/setup-pob.sh makes under `<root>/vendor`, with the bridge at `<root>/lua`.
    pub fn in_project(root: &Path) -> Self {
        let vendor = root.join("vendor");
        Self {
            luajit: vendor.join("luajit/src/luajit"),
            pob_root: vendor.join("PathOfBuilding-PoE2"),
            lua_utf8: vendor.join("lua-utf8/lua-utf8.so"),
            bridge: root.join("lua/bridge.lua"),
        }
    }

    /// Fails with the first path that does not exist.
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
