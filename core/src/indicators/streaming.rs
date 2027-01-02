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
    (4, $t:ty) => {
        ($t, $t, $t, $t)
    };
}

// Composite indicators own their recurrence. Preview runs it on a snapshot.
macro_rules! composite_stream {
    ($name:ident, $(batch $batch:ident;)? $(seed $seed:ident;)? $(use $path:path;)* ($first:ident $(,$input:ident)*),
     ($($key:ident : $ty:ty = $value:expr => $constant:ident),*), $count:tt,
     { $($field:ident: $state:ty = $initial:expr),* $(,)? },
     |$this:ident| $step:block $($method:item)*) => {
        pub mod stream {
            $(use $path;)*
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
                    $(if $input.len() != len {
                        return (0..len).map(|_| <output!($count, Option<f64>)>::default()).collect();
                    })*
                    composite_stream!(@history self, len, ($first $(,$input)*), ($($key),*), $($batch)? $(seed $seed)?)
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
                $($method)*
                pub fn reset(&mut self) { *self = Self::new($(self.$key),*); }
            }
        }
    };

    (@history $state:ident, $len:ident, ($($col:ident),+), ($($key:ident),*), ) => {
        (0..$len).map(|i| $state.commit($($col[i]),+)).collect()
    };
    (@history $state:ident, $len:ident, ($($col:ident),+), ($($key:ident),*), seed $seed:ident) => {
        super::$seed($state, $($col,)+ $($state.$key),*)
    };
    // Some averages recalculate their early outputs when the input grows.
    (@history $state:ident, $len:ident, ($($col:ident),+), ($($key:ident),*), $batch:ident) => {{
        for i in 0..$len {
            $state.commit($($col[i]),+);
        }
        super::$batch($($col,)+ $($state.$key),*)
    }};
}
