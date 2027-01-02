mod host;

use host::bindings::*;
use sha2::{Digest, Sha256};

#[test]
fn supplies_three_scheme_choices_and_the_local_picker_script_without_grants() {
    let (mut store, plugin) = host::load();
    let context = Context {
        settings: None,
        resources: None,
    };
    let bundle = plugin
        .call_supply_components(&mut store, &context)
        .expect("call supply-components")
        .expect("supply the picker without grants");

    let [picker] = bundle.templates.as_slice() else {
        panic!("expected one picker template");
    };
    assert_eq!(picker.name, "components/theme-picker.html");
    assert!(picker.source.contains("hidden"));
    for scheme in ["system", "light", "dark"] {
        assert!(
            picker.source.contains(&format!(r#"value="{scheme}""#)),
            "missing {scheme} option"
        );
    }

    let [script] = bundle.assets.as_slice() else {
        panic!("expected one picker script");
    };
    assert_eq!(script.path, "components/theme-picker.js");
    assert_eq!(script.media_type, "text/javascript");
    assert!(picker.source.contains(&format!("theme:{}", script.path)));
    assert_eq!(
        script.digest,
        format!("{:x}", Sha256::digest(&script.bytes))
    );
    let js = str::from_utf8(&script.bytes).expect("UTF-8 picker script");
    assert!(js.contains("--satz-schemes"), "missing theme property");
    assert!(js.contains("satz-color-mode"), "missing preference key");
}
