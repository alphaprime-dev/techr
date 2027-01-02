use techr_core::stream;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn max_ma_type() -> u8 {
    (0..=u8::MAX)
        .take_while(|&code| techr_core::MaType::from_code(code).is_some())
        .last()
        .expect("moving average codes start at zero")
}

fn nullable(value: f64) -> Option<f64> {
    value.is_finite().then_some(value)
}

fn series(values: &[f64]) -> Vec<Option<f64>> {
    values.iter().copied().map(nullable).collect()
}

fn number<T: Into<f64>>(value: Option<T>) -> f64 {
    value.and_then(|v| nullable(v.into())).unwrap_or(f64::NAN)
}

fn column<T: Into<f64>>(values: Vec<Option<T>>) -> Vec<f64> {
    values.into_iter().map(number).collect()
}

macro_rules! columns {
    ($result:ident, 0) => { JsValue::from(column($result)) };
    ($result:ident, $($index:tt),+) => {{
        let array = js_sys::Array::new();
        $(array.push(&JsValue::from(column($result.$index)));)+
        array.into()
    }};
}

macro_rules! point {
    ($result:ident, 0) => { JsValue::from(number($result)) };
    ($result:ident, $($index:tt),+) => {
        JsValue::from(vec![$(number($result.$index)),+])
    };
}

macro_rules! bind {
    ($batch:ident, $state:ident, ($($input:ident),+ $(; $optional:ident)?),
     ($($key:ident: $ty:ty),*), ($($arg:expr),*), ($($index:tt),+)) => {
        #[wasm_bindgen]
        #[derive(Default)]
        pub struct $state(stream::$state);

        // The native ABI takes one argument per column and per flat JS option.
        #[allow(clippy::too_many_arguments)]
        #[wasm_bindgen]
        impl $state {
            #[wasm_bindgen(constructor)]
            pub fn create($($key:Option<$ty>),*) -> Self {
                Self(stream::$state::new($($arg),*))
            }

            pub fn batch($($input:&[f64],)+ $($optional:Option<Vec<f64>>,)? $($key:Option<$ty>),*) -> JsValue {
                let result = techr_core::$batch(
                    $(&series($input),)+
                    $($optional.as_deref().map(series).as_deref(),)?
                    $($arg.into()),*
                );
                columns!(result, $($index),+)
            }

            pub fn initialize(&mut self, $($input:&[f64],)+ $($optional:Option<Vec<f64>>)? ) -> JsValue {
                let result = self.0.initialize(
                    $(&series($input),)+
                    $($optional.as_deref().map(series).as_deref(),)?
                );
                columns!(result, $($index),+)
            }

            pub fn preview(&self, $($input:f64,)+ $($optional:f64)?) -> JsValue {
                let result = self.0.preview($(nullable($input),)+ $(nullable($optional))?);
                point!(result, $($index),+)
            }

            pub fn commit(&mut self, $($input:f64,)+ $($optional:f64)?) -> JsValue {
                let result = self.0.commit($(nullable($input),)+ $(nullable($optional))?);
                point!(result, $($index),+)
            }

            pub fn reset(&mut self) { self.0.reset(); }
        }
    };
}

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
