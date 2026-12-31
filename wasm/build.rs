use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=indicators.txt");
    let mut bindings = String::new();
    // Both bindings and TypeScript declarations consume this catalog.
    for row in include_str!("indicators.txt").lines() {
        let [batch, state, columns, options, outputs]: [&str; 5] =
            row.split('|').collect::<Vec<_>>().try_into().unwrap();
        let mut params = Vec::new();
        let mut args = Vec::new();
        let mut keys = options.split(',').filter(|s| !s.is_empty()).peekable();
        // The JS options are named individually, while Rust groups related settings into arrays.
        while let Some(&key) = keys.peek() {
            let (group, size) = match key {
                "jaw_period" => ("periods", 3),
                "jaw_shift" => ("shifts", 3),
                "acceleration_init_long!" => ("long", 3),
                "acceleration_init_short!" => ("short", 3),
                "factor_wide!" => ("factors", 3),
                "roc1_period" if batch.starts_with("kst") => ("roc", 4),
                "ma1_period" => ("periods", 4),
                _ => (key.trim_end_matches('!'), 1),
            };
            let default = format!("stream::{state}::DEFAULT_{}", group.to_uppercase());
            let mut values = Vec::new();
            for i in 0..size {
                let key = keys.next().unwrap();
                let (name, ty) = key.strip_suffix('!').map_or((key, "usize"), |n| (n, "f64"));
                params.push(format!("{name}: {ty}"));
                let value = if name.ends_with("ma_type") {
                    format!("{name}.and_then(|v| techr_core::MaType::from_code(v as u8)).unwrap_or({default})")
                } else if size == 1 {
                    format!("{name}.unwrap_or({default})")
                } else {
                    format!("{name}.unwrap_or({default}[{i}])")
                };
                values.push(value);
            }
            args.push(if size == 1 {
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
        let columns = columns.replace(",trading_value", "; trading_value");
        bindings.push_str(&format!(
            "bind!({batch}, {state}, ({columns}), ({params}), ({args}), ({indices}));\n"
        ));
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("bindings.rs"), bindings).unwrap();
}
