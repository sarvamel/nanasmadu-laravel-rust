//! Items, products, variants, modifiers, and prices for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! [`NanasMaduServiceProvider`] registers the package's migrations. Register it in
//! your application:
//!
//! ```no_run
//! use laravel::Application;
//! use nanasmadu_laravel::NanasMaduServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(NanasMaduServiceProvider);
//!     })
//!     .create();
//! ```

mod provider;

pub use provider::NanasMaduServiceProvider;
