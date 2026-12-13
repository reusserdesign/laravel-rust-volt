use std::path::{Path, PathBuf};

use laravel::testing::prelude::*;
use livewire::Livewire;
use volt::Volt;

/// An application whose base path is a fresh temporary directory, so generators write there.
fn app(name: &str) -> (Application, PathBuf) {
    let base = std::env::temp_dir().join(format!("laravel-volt-generators-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("src")).unwrap();
    std::fs::write(base.join("src/lib.rs"), "pub mod livewire;\n").unwrap();

    let app = Application::configure()
        .for_testing(base.to_str().unwrap())
        .with_providers(|providers| {
            providers.add(Livewire::new()).add(Volt::new());
        })
        .create();
    (app, base)
}

fn read(base: &Path, path: &str) -> String {
    std::fs::read_to_string(base.join(path)).unwrap_or_else(|error| panic!("can't read `{path}`: {error}"))
}

#[laravel::test]
async fn make_volt_writes_a_component_and_registers_its_definition() {
    let (app, base) = app("component");

    app.command("make:volt posts.create")
        .await
        .assert_successful()
        .assert_error_output_contains("Created `src/livewire/posts_create.rs`.")
        .assert_error_output_contains("Created `resources/views/livewire/posts/create.html`.")
        .assert_error_output_missing("Add `pub mod livewire;`");

    let component = read(&base, "src/livewire/posts_create.rs");
    assert!(component.starts_with("volt::component! {"), "{component}");
    assert!(component.contains("pub PostsCreate(\"posts.create\") {"), "{component}");
    assert!(component.contains("view = \"livewire.posts.create\";"), "{component}");
    assert!(read(&base, "resources/views/livewire/posts/create.html").starts_with("<div>"));
    assert!(read(&base, "src/livewire/mod.rs").contains("        posts_create::PostsCreate::definition(),"));

    app.command("make:volt counter --inline --test")
        .await
        .assert_successful();
    assert!(read(&base, "src/livewire/counter.rs").contains("template = r#\""));
    assert!(!base.join("resources/views/livewire/counter.html").exists());
    assert!(read(&base, "tests/volt_counter.rs").contains("volt::testing::test(&app, \"counter\")"));

    app.command("make:volt counter")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("already exists");
}

#[laravel::test]
async fn the_paths_come_from_the_environment() {
    let base = std::env::temp_dir().join(format!("laravel-volt-generators-paths-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("src")).unwrap();
    let app = Application::configure()
        .for_testing(base.to_str().unwrap())
        .with_envs([("VOLT_COMPONENTS_PATH", "src/volt"), ("VOLT_VIEW_PATH", "volt")])
        .with_providers(|providers| {
            providers.add(Livewire::new()).add(Volt::new());
        })
        .create();

    app.command("make:volt about")
        .await
        .assert_successful()
        .assert_error_output_contains("Add `pub mod volt;` to src/lib.rs");
    assert!(read(&base, "src/volt/about.rs").contains("view = \"volt.about\";"));
    assert!(base.join("resources/views/volt/about.html").exists());
}
