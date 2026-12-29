use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=indicators.txt");
    let mut bindings = String::new();
    // Both bindings and TypeScript declarations consume this catalog.
    for row in include_str!("indicators.txt").lines() {
        let [batch, state, columns, options, outputs]: [&str; 5] =
            row.split('|').collect::<Vec<_>>().try_into().unwrap();
        let args = options
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| {
                let (name, ty) = s.strip_suffix('!').map_or((s, "usize"), |n| (n, "f64"));
                format!("{name}: {ty} => DEFAULT_{}", name.to_uppercase())
            })
            .collect::<Vec<_>>()
            .join(",");
        let fields = outputs.split(',').count();
        let indices = (0..fields)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let columns = columns.replace(",trading_value", "; trading_value");
        bindings.push_str(&format!(
            "bind!({batch}, {state}, ({columns}), ({args}), ({indices}));\n"
        ));
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("bindings.rs"), bindings).unwrap();
}
