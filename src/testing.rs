//! Testing Volt components, after `Volt::test()`. A Volt component is a Livewire component, so
//! [`test`] returns `livewire::testing`'s [`Testable`], with all of its steps and assertions.
//!
//! ```ignore
//! #[laravel::test(app = create)]
//! async fn the_counter_counts(app: Application) {
//!     let mut counter = volt::testing::test(&app, "counter").await;
//!
//!     counter.assert_see("0").call("increment").await.assert_set("count", 1).assert_see("2");
//! }
//! ```
//!
//! Enable the `testing` feature in your dev-dependencies to use it.

use laravel::testing::TestResponse;
pub use livewire::testing::{Testable, test, test_with};

/// Asserts a page renders the component registered as `name`, as `assertSeeVolt` does.
///
/// # Panics
///
/// Panics when the page doesn't render it.
#[track_caller]
pub fn assert_see_volt<'a>(response: &'a TestResponse, name: &str) -> &'a TestResponse {
    let marker = format!("wire:name=\"{name}\"");
    let html = response.text();
    assert!(
        html.contains(&marker) && html.contains("wire:snapshot="),
        "expected the page to render the `{name}` component:\n{html}"
    );
    response
}

/// Asserts a page doesn't render the component registered as `name`.
///
/// # Panics
///
/// Panics when the page renders it.
#[track_caller]
pub fn assert_dont_see_volt<'a>(response: &'a TestResponse, name: &str) -> &'a TestResponse {
    let marker = format!("wire:name=\"{name}\"");
    let html = response.text();
    assert!(
        !html.contains(&marker),
        "expected the page not to render the `{name}` component:\n{html}"
    );
    response
}
