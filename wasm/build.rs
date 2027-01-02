use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=indicators.txt");
    let mut bindings = String::new();
    // Both bindings and TypeScript declarations consume this catalog.
    for row in include_str!("indicators.txt").lines() {
        let fields = row.split('|').collect::<Vec<_>>();
        let [batch, state, columns, options, outputs, properties @ ..] = fields.as_slice() else {
            panic!("invalid catalog row: {row}");
        };
        let batch = batch.split(':').next().unwrap();
        let mut params = Vec::new();
        let mut args = Vec::new();
        // Options use ! for floats and # for MaType selectors. A setting
        // like periods=jaw_period+teeth_period+lips_period binds a Rust array.
        for option in options.split(',').filter(|s| !s.is_empty()) {
            let (group, members) = option.split_once('=').unwrap_or((option, option));
            let group = group.trim_end_matches(['!', '#']).to_uppercase();
            let mut values = Vec::new();
            for (i, member) in members.split('+').enumerate() {
                let name = member.trim_end_matches(['!', '#']);
                let ty = if member.ends_with('!') {
                    "f64"
                } else {
                    "usize"
                };
                params.push(format!("{name}: {ty}"));
                let mut default = format!("stream::{state}::DEFAULT_{group}");
                if option != members {
                    default.push_str(&format!("[{i}]"));
                }
                let value = if member.ends_with('#') {
                    format!("{name}.and_then(|v| techr_core::MaType::from_code(v as u8)).unwrap_or({default})")
                } else {
                    format!("{name}.unwrap_or({default})")
                };
                values.push(value);
            }
            args.push(if option == members {
                values.pop().unwrap()
            } else {
                format!("[{}]", values.join(","))
            });
        }
        let params = params.join(",");
        let args = args.join(",");
        let fields = outputs.split(',').count();
        let indices = (0..fields)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let columns = match columns.strip_suffix('?') {
            Some(inputs) => {
                let (required, optional) = inputs.rsplit_once(',').unwrap();
                format!("{required};{optional}")
            }
            None => columns.to_string(),
        };
        bindings.push_str(&format!(
            "bind!({batch}, {state}, ({columns}), ({params}), ({args}), ({indices}));\n"
        ));
        for property in properties {
            bindings.push_str(&format!(
                "#[wasm_bindgen] impl {state} {{ pub fn {property}(&self) -> usize {{ self.0.{property}() }} }}\n"
            ));
        }
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("bindings.rs"), bindings).unwrap();
}
