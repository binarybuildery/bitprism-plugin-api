//! Turning a plugin's traits into its wasm exports: [`crate::export!`], and the calls the exports
//! it writes make, which carry each export's encoding.

/// Exports a plugin: `metadata`, plus the exports of each trait named after the colon.
///
/// ```ignore
/// plugin_api::export!(IpAddress: Render, Encode);
/// ```
///
/// Name exactly the traits the plugin implements: BitPrism tells what a plugin can do from the
/// exports it finds. Needs the crate's `plugin` feature; outside wasm it writes nothing, so tests
/// call the traits directly.
#[macro_export]
macro_rules! export {
    ($plugin:ty $(: $($exports:ident),+)? $(,)?) => {
        #[cfg(target_arch = "wasm32")]
        const _: () = {
            #[unsafe(no_mangle)]
            pub extern "C" fn metadata() -> i32 {
                $crate::export::json(<$plugin as $crate::Plugin>::metadata)
            }
            $($($crate::__export_trait!($exports, $plugin);)+)?
        };
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __export_trait {
    (Render, $plugin:ty) => {
        $crate::__export_trait!(@one render, $plugin, Render);
    };
    (Encode, $plugin:ty) => {
        $crate::__export_trait!(@one encode, $plugin, Encode);
    };
    (Measure, $plugin:ty) => {
        $crate::__export_trait!(@one measure, $plugin, Measure);
    };
    (Links, $plugin:ty) => {
        $crate::__export_trait!(@one links, $plugin, Links);
    };
    (Graph, $plugin:ty) => {
        $crate::__export_trait!(@one graph, $plugin, Graph);
    };
    (Images, $plugin:ty) => {
        $crate::__export_trait!(@one image_size, $plugin, Images);
        $crate::__export_trait!(@one image, $plugin, Images);
    };
    (Text, $plugin:ty) => {
        $crate::__export_trait!(@one text, $plugin, Text);
    };
    (@one $name:ident, $plugin:ty, $trait:ident) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn $name() -> i32 {
            $crate::export::msgpack(<$plugin as $crate::$trait>::$name)
        }
    };
}

#[cfg(all(feature = "plugin", target_arch = "wasm32"))]
pub use answer::{json, msgpack};

#[cfg(all(feature = "plugin", target_arch = "wasm32"))]
mod answer;
