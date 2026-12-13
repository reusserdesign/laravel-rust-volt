//! Single-definition Livewire components for
//! [Laravel for Rust](https://github.com/laravel/rust-framework), after
//! [Livewire Volt](https://github.com/livewire/volt): a component's state, actions, computed
//! values, hooks, validation rules, layout, title, and template in one place, on top of
//! [laravel-rust-livewire](https://github.com/reusserdesign/laravel-rust-livewire).
//!
//! PHP's Volt compiles the `<?php ... ?>` block at the top of a Blade file into a Livewire
//! component. [`component!`] does the same for a Rust file: it compiles a block of state,
//! settings, and methods into a Livewire component:
//!
//! ```ignore
//! volt::component! {
//!     pub Counter("counter") {
//!         state {
//!             count: i64 = 0,
//!         }
//!
//!         template = r#"
//!             <div>
//!                 <h1>{{ count }} × 2 = {{ double }}</h1>
//!                 <button wire:click="increment">+</button>
//!             </div>
//!         "#;
//!
//!         pub fn increment(&mut self) {
//!             self.count += 1;
//!         }
//!
//!         #[computed]
//!         fn double(&self) -> i64 {
//!             self.count * 2
//!         }
//!     }
//! }
//! ```
//!
//! Volt components are Livewire components, so register their definitions with Livewire, and
//! install Volt beside it for `make:volt`:
//!
//! ```ignore
//! providers
//!     .add(livewire::Livewire::new().component(Counter::definition()))
//!     .add(volt::Volt::new());
//! ```

use std::path::Path;
use std::sync::Arc;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::routing::{Route, Router};
use livewire::{Component, Definition, Invocation, Render, State};

pub mod commands;
#[cfg(feature = "testing")]
pub mod testing;

pub use volt_macros::component;

/// The package's settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoltConfig {
    /// Where `make:volt` writes components, relative to the application's base path.
    /// `VOLT_COMPONENTS_PATH` sets it; it defaults to `src/livewire`, where `make:livewire`
    /// writes too.
    pub components_path: String,
    /// Where `make:volt` writes views, as a dotted view path. `VOLT_VIEW_PATH` sets it; it
    /// defaults to `livewire`.
    pub view_path: String,
}

impl VoltConfig {
    /// The settings in `env`, with Volt's defaults for the ones it doesn't set.
    #[must_use]
    pub fn from_env(env: &Env) -> Self {
        let string = |key: &str, default: &str| {
            env.get::<String>(key)
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| default.to_owned())
        };
        Self {
            components_path: string("VOLT_COMPONENTS_PATH", "src/livewire")
                .trim_end_matches('/')
                .to_owned(),
            view_path: string("VOLT_VIEW_PATH", "livewire").trim_matches('.').to_owned(),
        }
    }
}

/// The Volt service provider, which adds the `make:volt` command. Install it beside Livewire's.
#[derive(Debug, Clone, Default)]
pub struct Volt;

impl Volt {
    /// The provider.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl ServiceProvider for Volt {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(VoltConfig::from_env(env));
    }

    fn register(&self, app: &mut Registrar) {
        app.commands().add::<commands::MakeVolt>();
    }
}

/// Registers a full-page Volt component at `uri`, as `Volt::route()` does.
pub fn route<'r>(router: &'r mut Router, uri: &str, name: &str) -> &'r mut Route {
    livewire::route(router, uri, name)
}

/// Definitions for every `.html` view below `directory`, as `Volt::mount()` registers a
/// directory of components. A view whose name matches one of `defined` keeps that definition;
/// every other view becomes a stateless component that renders the file. Names are paths
/// without the extension, with dots for slashes: `pages/about.html` is `pages.about`.
///
/// A relative `directory` resolves against the current directory, which is the application's
/// base path when it runs; pass an absolute path, such as one built with
/// `env!("CARGO_MANIFEST_DIR")`, to read it from elsewhere.
///
/// ```ignore
/// let components = volt::mount("resources/views/volt", vec![Counter::definition()])?;
/// providers.add(livewire::Livewire::new().components(components));
/// ```
///
/// # Errors
///
/// Fails when the directory or a view can't be read.
pub fn mount(directory: impl AsRef<Path>, defined: Vec<Definition>) -> std::io::Result<Vec<Definition>> {
    let directory = directory.as_ref();
    let mut definitions = defined;
    let mut views = Vec::new();
    collect(directory, directory, &mut views)?;
    views.sort();
    for (name, path) in views {
        if definitions.iter().any(|definition| definition.name() == name) {
            continue;
        }
        let source: Arc<str> = std::fs::read_to_string(&path)?.into();
        definitions.push(Definition::new(name, move || ViewComponent {
            source: Arc::clone(&source),
        }));
    }
    Ok(definitions)
}

fn collect(root: &Path, directory: &Path, views: &mut Vec<(String, std::path::PathBuf)>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(root, &path, views)?;
            continue;
        }
        if path.extension().and_then(|extension| extension.to_str()) != Some("html") {
            continue;
        }
        let Ok(relative) = path.strip_prefix(root) else {
            continue;
        };
        let name = relative
            .with_extension("")
            .components()
            .map(|part| part.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join(".");
        views.push((name, path));
    }
    Ok(())
}

/// A stateless component that renders a template, as a Volt file without PHP renders its Blade.
#[derive(Debug, Clone)]
pub struct ViewComponent {
    source: Arc<str>,
}

impl ViewComponent {
    /// A component that renders `source`, in the views' Jinja syntax.
    pub fn new(source: impl Into<Arc<str>>) -> Self {
        Self { source: source.into() }
    }
}

impl Component for ViewComponent {
    fn state(&self) -> laravel::Result<State> {
        Ok(State::new())
    }

    fn restore(&mut self, _state: State) -> laravel::Result<()> {
        Ok(())
    }

    async fn render<'a>(&'a mut self, _cx: Invocation<'a>) -> laravel::Result<Render> {
        Ok(livewire::template(self.source.to_string()))
    }
}

#[doc(hidden)]
pub mod __private {
    //! What `volt::component!` expands to. Not public API.

    pub use serde;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_come_from_the_environment() {
        let config = VoltConfig::from_env(&Env::from_iter([("VOLT_COMPONENTS_PATH", "src/volt/")]));
        assert_eq!(config.components_path, "src/volt");
        assert_eq!(config.view_path, "livewire");
    }
}
