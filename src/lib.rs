//! Static component supply. All page-specific data stays in Tera.
use satz_wit::bindings::components::{ComponentBundle, Context, File, Guest, Problem, Template};
use sha2::{Digest, Sha256};

satz_wit::embed_manifest!();
struct Component;

impl Guest for Component {
    fn supply_components(_: Context) -> Result<ComponentBundle, Problem> {
        let bytes = include_bytes!("../assets/theme-picker.js");
        Ok(ComponentBundle {
            templates: vec![Template {
                name: "components/theme-picker.html".into(),
                source: include_str!("../templates/theme-picker.html").into(),
            }],
            assets: vec![File {
                path: "components/theme-picker.js".into(),
                media_type: "text/javascript".into(),
                bytes: bytes.to_vec(),
                digest: format!("{:x}", Sha256::digest(bytes)),
            }],
        })
    }
}
// Check the typed entry point on native builds too.
const _: fn(Context) -> Result<ComponentBundle, Problem> = Component::supply_components;
satz_wit::export_capabilities!(@typed Component);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supplies_a_template_and_its_fingerprinted_asset_without_grants() {
        let bundle = Component::supply_components(Context {
            settings: None,
            resources: None,
        })
        .expect("component");
        assert_eq!(bundle.templates.len(), 1);
        assert_eq!(bundle.assets.len(), 1);
        let partial = &bundle.templates[0];
        assert_eq!(partial.name, "components/theme-picker.html");
        for scheme in ["system", "light", "dark"] {
            assert!(
                partial.source.contains(&format!(r#"value="{scheme}""#)),
                "{scheme}"
            );
        }
        let asset = &bundle.assets[0];
        assert_eq!(asset.media_type, "text/javascript");
        assert_eq!(asset.path, "components/theme-picker.js");
        assert!(partial.source.contains(&asset.path));
        assert!(!asset.bytes.is_empty());
        assert_eq!(asset.digest, format!("{:x}", Sha256::digest(&asset.bytes)));
    }
}
