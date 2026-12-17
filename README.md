# Volt for Laravel for Rust

Single-definition Livewire components for [Laravel for Rust](https://github.com/laravel/rust-framework), after [Livewire Volt](https://github.com/livewire/volt): a component's state, actions, computed values, hooks, validation rules, layout, title, and template written together in one place, on top of [laravel-rust-livewire](https://github.com/reusserdesign/laravel-rust-livewire).

## Install

```toml
[dependencies]
laravel-rust-livewire = "0.4"
laravel-rust-volt = "0.3"

[dev-dependencies]
laravel-rust-volt = { version = "0.3", features = ["testing"] }
```

The crates import as `livewire` and `volt`. They need `laravel-rust` 0.4 and Rust 1.99.

Define a component with `volt::component!`. Its `state` block is the initial state, as `state([...])`; each field is a property, with its first value after `=`:

```rust
// src/livewire/counter.rs
volt::component! {
    pub Counter("counter") {
        state {
            count: i64 = 0,
        }

        template = r#"
            <div>
                <h1>{{ count }} × 2 = {{ double }}</h1>
                <button wire:click="increment">+</button>
            </div>
        "#;

        pub fn increment(&mut self) {
            self.count += 1;
        }

        #[computed]
        fn double(&self) -> i64 {
            self.count * 2
        }
    }
}
```

Volt components are Livewire components, so register their definitions with Livewire, and install Volt beside it for `make:volt`:

```rust
Application::configure().with_providers(|providers| {
    providers
        .add(livewire::Livewire::new().components(crate::livewire::components()))
        .add(volt::Volt::new());
})
```

where `components()` lists `Counter::definition()` (`make:volt` keeps the list for you). Render them as any Livewire component, with `{{ livewire("counter") }}` in a view or `volt::route(route, "/counter", "counter")` as a page.

## The API

| Volt (PHP) | Here |
| --- | --- |
| `state(['count' => 0])` | The `state` block: `count: i64 = 0`. A field without `=` starts as its `Default`; text values convert to `String`. `#[locked]` locks a field, as `->locked()`. |
| Closures (`$increment = fn () => ...`), `action()` | Methods in the block: `pub` methods are actions, sync or `async`, and take the browser's arguments, a `&mut Wire` (dispatching, redirecting, errors), and the `&Request` as they need. |
| `computed(fn)` | `#[computed]` methods, read in the template by name |
| `with(...)` | More `#[computed]` methods |
| `mount`, `boot`, `booted`, `hydrate`, `dehydrate`, `rendering`, `rendered`, `exception` | Methods with those names; `mount` receives mount parameters by parameter name |
| `updating(['title' => fn])`, `updated(...)` | `updating_title` / `updated_title`, or `updating` / `updated` for every property |
| `rules([...])` | `#[validate(...)]` on state fields, with the framework's rules; validate with `wire.validate(self).await?` |
| `on(['event' => fn])` | `#[on("event")]` on an action |
| `layout()`, `title()` | `layout = "layouts.app";`, `title = "Counter";`, or a `fn title(&self) -> String` |
| `#[Lazy]`, `placeholder()` | `lazy;` (or `lazy = "on-load";`), `placeholder = "<div>Loading...</div>";` |
| `$this->dispatch()`, `redirect()`, `addError()`, ... | `wire.dispatch`, `wire.redirect`, `wire.add_error`, ...: livewire's `Wire` |
| `Volt::route('/counter', 'counter')` | `volt::route(route, "/counter", "counter")` |
| `Volt::mount([...paths])` | `volt::mount(directory, defined)` |
| `Volt::test('counter')` | `volt::testing::test(&app, "counter")` |

Templates are the framework's Jinja views. They receive the state's properties by name, the computed values, and `errors`, so `{{ count }}` reads as Blade's `{{ $count }}`. Without `template`, `view = "livewire.counter";` renders a view, and without either the component renders the view named after it, such as `resources/views/livewire/counter.html`.

The macro defines a struct named after the component, with a `pub` field for each state field, a `Default` with the given values, the methods written in the block, and `definition()`. Outer attributes, such as `#[derive(Debug)]` or doc comments, go on the struct.

## Differences from PHP

PHP's Volt compiles the `<?php ... ?>` block at the top of a Blade file into a Livewire class at runtime. Rust compiles ahead of time and has no Blade, so `volt::component!` compiles a block of state, settings, and methods into a Livewire component when the application builds, with its template inline (`template = ...`) or in a view beside it. The functional API is the same idea, typed: the state is a struct's fields instead of loose variables, actions and hooks are methods instead of closures, and mistakes such as an action with the wrong signature fail at compile time rather than at request time.

`volt::mount` adapts `Volt::mount`: it reads a directory of `.html` views and returns a definition for each, named by its path (`pages/about.html` is `pages.about`). A view that a definition already covers keeps that definition; any other becomes a stateless, template-only component. Pass the result to `Livewire::components`.

Not ported: the class-based API inside Blade files (write an ordinary Livewire component instead), `protect()` (use a private method), `js()` (call `wire.js` from an action), `form()`, `uses()` traits, `usesPagination()`, the Folio integration, and `volt:install` (installing the provider is enough). File uploads need nothing like `usesFileUploads()`: an `Option<livewire::TemporaryUpload>` state field just works.

## Commands

`cargo run -- make:volt posts.create` writes `src/livewire/posts_create.rs` with a `volt::component!` definition, `resources/views/livewire/posts/create.html`, and adds `posts_create::PostsCreate::definition()` to `components()` in `src/livewire/mod.rs`. `--inline` puts the template in the definition, `--test` adds a test, and `--force` overwrites.

## Configuration

| Variable | Default | |
| --- | --- | --- |
| `VOLT_COMPONENTS_PATH` | `src/livewire` | Where `make:volt` writes definitions |
| `VOLT_VIEW_PATH` | `livewire` | Where `make:volt` writes views |

Every Livewire setting (`LIVEWIRE_*`) applies to Volt components too.

## Testing

```rust
#[laravel::test]
async fn the_counter_counts(app: Application) {
    let mut counter = volt::testing::test(&app, "counter").await;

    counter.assert_see("0 × 2 = 0").call("increment").await.assert_set("count", 1).assert_see("1 × 2 = 2");
}
```

`volt::testing::test` returns `livewire::testing`'s `Testable`, with all of its steps and assertions. `assert_see_volt` asserts a page renders a component, as `assertSeeVolt`, and `assert_dont_see_volt` that it doesn't.

Run the package's own tests with:

```shell
cargo test --all-features
```

## License

MIT.
