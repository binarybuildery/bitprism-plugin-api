//! Turning a plugin's traits into its wasm exports: [`crate::export!`], and the calls the exports
//! it writes make, which carry each export's encoding.

/// Exports a plugin: `metadata`, plus the exports of each trait named after the colon.
///
/// ```ignore
/// plugin_api::export!(IpAddress: Render, Encode);
/// ```
///
/// Name exactly the traits the plugin implements: BitPrism tells what a plugin can do from the
/// exports it finds; naming one it doesn't implement fails to compile. Needs the crate's `plugin`
/// feature; outside wasm it writes no exports, so tests call the traits directly, and
/// [`crate::check::plugin`] checks the traits named cover what the metadata shows.
#[macro_export]
macro_rules! export {
    ($plugin:ty $(: $($exports:ident),+)? $(,)?) => {
        #[cfg(target_arch = "wasm32")]
        const _: () = {
            #[unsafe(no_mangle)]
            pub extern "C" fn metadata() -> i32 {
                $crate::macro_support::json(<$plugin as $crate::Plugin>::metadata())
            }
            $($($crate::__export_trait!($exports, $plugin);)+)?
        };
        impl $crate::macro_support::Exported for $plugin {
            const EXPORTS: &'static [&'static [&'static str]] =
                &[$($($crate::__exports_of!($exports)),+)?];
        }
        const _: () = {
            const fn implements<T: $crate::Plugin>() {}
            implements::<$plugin>();
        };
        $($(const _: () = {
            const fn implements<T: $crate::$exports>() {}
            implements::<$plugin>();
        };)+)?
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
            $crate::macro_support::msgpack(<$plugin as $crate::$trait>::$name)
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __exports_of {
    (Render) => {
        &[$crate::exports::RENDER]
    };
    (Encode) => {
        &[$crate::exports::ENCODE]
    };
    (Measure) => {
        &[$crate::exports::MEASURE]
    };
    (Links) => {
        &[$crate::exports::LINKS]
    };
    (Graph) => {
        &[$crate::exports::GRAPH]
    };
    (Images) => {
        &[$crate::exports::IMAGE_SIZE, $crate::exports::IMAGE]
    };
    (Text) => {
        &[$crate::exports::TEXT]
    };
}

/// What [`crate::export!`] exports for a plugin, for [`crate::check::plugin`].
pub trait Exported: crate::Plugin {
    /// The exports of each trait named in `export!`.
    const EXPORTS: &'static [&'static [&'static str]];
}

#[cfg(all(feature = "plugin", target_arch = "wasm32"))]
pub use answer::{json, msgpack};

#[cfg(all(feature = "plugin", target_arch = "wasm32"))]
mod answer;
