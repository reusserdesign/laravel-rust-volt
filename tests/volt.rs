mod common;

use laravel::testing::prelude::*;
use livewire::Params;
use serde_json::json;
use volt::testing::{assert_dont_see_volt, assert_see_volt, test, test_with};

#[laravel::test(app = common::create)]
async fn state_starts_with_its_defaults_and_actions_change_it(app: Application) {
    let mut counter = test(&app, "counter").await;

    counter
        .assert_set("count", 0)
        .assert_set("step", 1)
        .assert_see("0 × 2 = 0");
    counter
        .call("increment")
        .await
        .assert_set("count", 1)
        .assert_see("1 × 2 = 2");
    counter
        .call_with("add", [4])
        .await
        .assert_set("count", 5)
        .assert_returned(5);
}

#[laravel::test(app = common::create)]
async fn locked_state_refuses_updates(app: Application) {
    let mut counter = test(&app, "counter").await;

    counter.set("count", 9).await.assert_set("count", 9);
    counter.set("step", 100).await.assert_status(500);
}

#[laravel::test(app = common::create)]
async fn async_actions_reach_the_wire_and_views_render_the_state(app: Application) {
    let mut todos = test(&app, "todos").await;

    todos.assert_see("Write tests").assert_see("Remaining: 1");
    todos
        .call("add")
        .await
        .assert_has_errors(&["draft"])
        .assert_count("todos", 1);
    todos.set("draft", "Ship it").await.call("add").await;
    todos
        .assert_has_no_errors()
        .assert_count("todos", 2)
        .assert_see_in_order(&["Write tests", "Ship it"])
        .assert_see("Remaining: 2")
        .assert_dispatched_with("todo-added", json!({ "todo": "Ship it" }));
}

#[laravel::test(app = common::create)]
async fn rules_validate_the_state(app: Application) {
    let mut post = test(&app, "create-post").await;

    post.call("save")
        .await
        .assert_has_errors(&["title"])
        .assert_set("saved", false);
    post.set("title", "  Hello  ").await.assert_set("title", "Hello");
    post.call("save")
        .await
        .assert_has_no_errors()
        .assert_set("saved", true)
        .assert_redirect("/posts");
}

#[laravel::test(app = common::create)]
async fn mount_takes_parameters_by_name_and_hooks_run(app: Application) {
    let mut greeter = test_with(&app, "greeter", Params::new().with("name", "Taylor")).await;
    greeter
        .assert_see("Hello, Taylor!")
        .assert_set("log", json!(["mount POST"]));

    greeter
        .refresh()
        .await
        .assert_set("log", json!(["mount POST", "hydrate"]));

    let mut stranger = test(&app, "greeter").await;
    stranger.assert_see("Hello, stranger!");
}

#[laravel::test(app = common::create)]
async fn listeners_handle_events(app: Application) {
    let mut greeter = test(&app, "greeter").await;

    greeter
        .dispatch("rename", json!({ "name": "Abigail" }))
        .await
        .assert_see("Hello, Abigail!");
}

#[laravel::test(app = common::create)]
async fn lazy_components_show_their_placeholder_first(app: Application) {
    let mut feed = test(&app, "feed").await;

    feed.assert_see("Loading the feed...").assert_dont_see("2 items");
}

#[laravel::test(app = common::create)]
async fn renderless_actions_keep_the_html(app: Application) {
    let mut inbox = test(&app, "inbox").await;

    inbox.call("peek").await.assert_returned(3);
    assert!(inbox.effects()["html"].is_null());
}

#[laravel::test(app = common::create)]
async fn full_page_components_get_their_layout_and_title(app: Application) {
    app.get("/posts/7")
        .await
        .assert_ok()
        .assert_see("Post 7")
        .assert_see_html("<title>Post 7</title>")
        .assert_see_html("<main>");

    let response = app.get("/counter").await;
    response.assert_ok();
    assert_see_volt(&response, "counter");
}

#[laravel::test(app = common::create)]
async fn pages_render_volt_components_from_views(app: Application) {
    let response = app.get("/").await;

    response.assert_ok().assert_see_html("data-update-uri");
    assert_see_volt(&response, "counter");
    assert_dont_see_volt(&response, "todos");
}

#[laravel::test(app = common::create)]
async fn mounted_views_become_stateless_components(app: Application) {
    let mut about = test(&app, "about").await;
    about.assert_see("About").assert_set("count", serde_json::Value::Null);

    let mut contact = test(&app, "pages.contact").await;
    contact.assert_see("Contact us");

    let mut counter = test(&app, "counter").await;
    counter.assert_dont_see("Shadowed");
}

#[test]
fn mount_names_views_by_their_path() {
    let definitions = volt::mount(
        concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/resources/views/volt"),
        Vec::new(),
    )
    .unwrap();
    let names: Vec<&str> = definitions.iter().map(livewire::Definition::name).collect();
    assert_eq!(names, ["about", "counter", "pages.contact"]);
    assert!(volt::mount("/nonexistent/volt", Vec::new()).is_err());
}
