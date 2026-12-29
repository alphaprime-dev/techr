macro_rules! output {
    (1, $t:ty) => {
        $t
    };
    (2, $t:ty) => {
        ($t, $t)
    };
    (3, $t:ty) => {
        ($t, $t, $t)
    };
    (5, $t:ty) => {
        ($t, $t, $t, $t, $t)
    };
}
macro_rules! latest {
    (1, $x:ident) => {
        $x.last().copied().flatten()
    };
    (2, $x:ident) => {
        (
            $x.0.last().copied().flatten(),
            $x.1.last().copied().flatten(),
        )
    };
    (3, $x:ident) => {
        (
            $x.0.last().copied().flatten(),
            $x.1.last().copied().flatten(),
            $x.2.last().copied().flatten(),
        )
    };
    (5, $x:ident) => {
        (
            $x.0.last().copied().flatten(),
            $x.1.last().copied().flatten(),
            $x.2.last().copied().flatten(),
            $x.3.last().copied().flatten(),
            $x.4.last().copied().flatten(),
        )
    };
}
// Fixed lookbacks retain only the suffix needed by the next observation.
// Keep the batch kernels as the authority for gap and warm-up semantics.
macro_rules! window_stream {
    ($name:ident, $batch:ident, ($first:ident $(,$input:ident)*),
     ($($key:ident : $ty:ty = $value:expr => $constant:ident),*), $limit:expr,
     $count:tt) => {
        pub mod stream {
            type Series = Vec<Option<f64>>;
            #[derive(Clone)]
            pub struct $name {
                $($key: $ty,)*
                capacity: usize,
                $first: Series,
                $($input: Series,)*
            }
            impl Default for $name {
                fn default() -> Self { Self::new($(Self::$constant),*) }
            }
            impl $name {
                $(pub const $constant:$ty = $value;)*
                pub fn new($($key:$ty),*) -> Self {
                    Self { $($key,)* capacity: $limit, $first:vec![], $($input:vec![],)* }
                }
                pub fn initialize(&mut self, $first:&[Option<f64>], $($input:&[Option<f64>]),*) -> output!($count, Series) {
                    self.reset();
                    let len = $first.len();
                    if true $(&& $input.len() == len)* {
                        let start = len.saturating_sub(self.capacity);
                        self.$first.extend_from_slice(&$first[start..]);
                        $(self.$input.extend_from_slice(&$input[start..]);)*
                    }
                    super::$batch($first, $($input,)* $(self.$key.into()),*)
                }
                pub fn preview(&self, $first:impl Into<Option<f64>>, $($input:impl Into<Option<f64>>),*) -> output!($count, Option<f64>) {
                    self.clone().commit($first,$($input),*)
                }
                pub fn commit(&mut self, $first:impl Into<Option<f64>>, $($input:impl Into<Option<f64>>),*) -> output!($count, Option<f64>) {
                    self.$first.push($first.into());
                    $(self.$input.push($input.into());)*
                    let result = super::$batch(&self.$first, $(&self.$input,)* $(self.$key.into()),*);
                    if self.$first.len() > self.capacity {
                        self.$first.remove(0);
                        $(self.$input.remove(0);)*
                    }
                    latest!($count, result)
                }
                pub fn reset(&mut self) {
                    self.$first.clear();
                    $(self.$input.clear();)*
                }
            }
        }
    };
}

// Composite indicators own their recurrence. Preview runs it on a snapshot.
macro_rules! composite_stream {
    ($name:ident, ($first:ident $(,$input:ident)*),
     ($($key:ident : $ty:ty = $value:expr => $constant:ident),*), $count:tt,
     { $($field:ident: $state:ty = $initial:expr),* $(,)? },
     |$this:ident| $step:block) => {
        pub mod stream {
            use crate::stream::*;
            type Series = Vec<Option<f64>>;
            #[derive(Clone)]
            pub struct $name {
                $($key: $ty,)*
                $($field: $state,)*
            }
            impl Default for $name {
                fn default() -> Self { Self::new($(Self::$constant),*) }
            }
            impl $name {
                $(pub const $constant:$ty = $value;)*
                pub fn new($($key:$ty),*) -> Self {
                    Self { $($key,)* $($field:$initial,)* }
                }
                pub fn initialize(&mut self, $first:&[Option<f64>], $($input:&[Option<f64>]),*) -> output!($count, Series) {
                    self.reset();
                    let len = $first.len();
                    (0..len).map(|i| {
                        if false $(|| $input.len() != len)* {return Default::default();}
                        self.commit($first[i],$($input[i]),*)
                    }).collect()
                }
                pub fn preview(&self, $first:impl Into<Option<f64>>, $($input:impl Into<Option<f64>>),*) -> output!($count, Option<f64>) {
                    self.clone().commit($first,$($input),*)
                }
                pub fn commit(&mut self, $first:impl Into<Option<f64>>, $($input:impl Into<Option<f64>>),*) -> output!($count, Option<f64>) {
                    let $first = $first.into();
                    $(let $input = $input.into();)*
                    let $this = self;
                    $step
                }
                pub fn reset(&mut self) { *self = Self::new($(self.$key),*); }
            }
        }
    };
}
