# nanasmadu-laravel

`nanasmadu-laravel` menyediakan items, products, variants, modifiers, and prices untuk aplikasi Laravel for Rust.

Provider `NanasMaduServiceProvider` mendaftarkan migrasi package. Daftarkan provider
di aplikasi:

```rust
use laravel::Application;
use nanasmadu_laravel::NanasMaduServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(NanasMaduServiceProvider);
    })
    .create();
```
