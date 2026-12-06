// 图标语义已下沉到 `gfs-state` crate；egui 端只保留对自带 SVG 资源的检查。
pub use gfs_state::icon_name::{Icon, MotionKind};

#[cfg(test)]
mod tests {
    use super::Icon;

    #[test]
    fn every_icon_has_a_vendored_asset() {
        for icon in Icon::ALL {
            let path = format!(
                "{}/resources/icons/{}",
                env!("CARGO_MANIFEST_DIR"),
                icon.asset()
            );
            assert!(std::path::Path::new(&path).is_file(), "missing {path}");
        }
    }
}
