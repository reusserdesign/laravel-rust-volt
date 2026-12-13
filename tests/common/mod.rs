#![allow(dead_code)]

use laravel::foundation::ApplicationBuilder;
use laravel::http::Request;
use laravel::testing::prelude::*;
use livewire::{Livewire, Wire};
use serde_json::json;
use volt::Volt;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures"))
        .with_providers(|providers| {
            providers.add(Livewire::new().components(components())).add(Volt::new());
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.view("/", "home");
                volt::route(route, "/counter", "counter");
                volt::route(route, "/posts/{post}", "show-post");
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

pub fn components() -> Vec<livewire::Definition> {
    let defined = vec![
        Counter::definition(),
        Todos::definition(),
        CreatePost::definition(),
        Greeter::definition(),
        ShowPost::definition(),
        Feed::definition(),
        Inbox::definition(),
    ];
    volt::mount(
        concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/resources/views/volt"),
        defined,
    )
    .expect("the fixture views can be read")
}

volt::component! {
    /// A counter, as Volt's documentation starts with.
    #[derive(Debug)]
    pub Counter("counter") {
        state {
            count: i64 = 0,
            #[locked]
            step: i64 = 1,
        }

        template = r#"
            <div>
                <h1>{{ count }} × 2 = {{ double }}</h1>
                <button wire:click="increment">+</button>
            </div>
        "#;

        pub fn increment(&mut self) {
            self.count += self.step;
        }

        pub fn add(&mut self, amount: i64) -> i64 {
            self.count += amount;
            self.count
        }

        #[computed]
        fn double(&self) -> i64 {
            self.count * 2
        }
    }
}

volt::component! {
    pub Todos("todos") {
        state {
            todos: Vec<String> = vec!["Write tests".to_owned()],
            draft: String,
        }

        view = "livewire.todos";

        pub async fn add(&mut self, wire: &mut Wire) {
            let todo = std::mem::take(&mut self.draft);
            if todo.is_empty() {
                wire.add_error("draft", "Write something first.");
                return;
            }
            wire.reset_error_bag(&[]);
            self.todos.push(todo.clone());
            wire.dispatch("todo-added", json!({ "todo": todo }));
        }

        #[computed]
        async fn remaining(&self) -> laravel::Result<usize> {
            Ok(self.todos.len())
        }
    }
}

volt::component! {
    pub CreatePost("create-post") {
        state {
            #[validate(required, min_length(3))]
            title: String,
            saved: bool,
        }

        template = r#"<form>{{ title }}{% if error("title") %}<p>{{ error("title") }}</p>{% endif %}</form>"#;

        pub async fn save(&mut self, wire: &mut Wire) -> laravel::Result<()> {
            wire.validate(self).await?;
            self.saved = true;
            wire.redirect("/posts");
            Ok(())
        }

        pub fn updated_title(&mut self) {
            self.title = self.title.trim().to_owned();
        }
    }
}

volt::component! {
    pub Greeter("greeter") {
        state {
            greeting: String = "Hello",
            name: String,
            log: Vec<String>,
        }

        template = r#"<p>{{ greeting }}, {{ name }}!</p>"#;

        pub fn mount(&mut self, name: Option<String>, request: &Request) {
            self.name = name.unwrap_or_else(|| "stranger".to_owned());
            self.log.push(format!("mount {}", request.method()));
        }

        pub fn hydrate(&mut self) {
            self.log.push("hydrate".to_owned());
        }

        #[on("rename")]
        pub fn rename(&mut self, name: String) {
            self.name = name;
        }
    }
}

volt::component! {
    pub ShowPost("show-post") {
        state {
            post: i64,
        }

        layout = "layouts.app";
        template = r#"<article>Post {{ post }}</article>"#;

        fn title(&self) -> String {
            format!("Post {}", self.post)
        }
    }
}

volt::component! {
    pub Feed("feed") {
        state {
            items: Vec<String>,
        }

        lazy;
        placeholder = "<div>Loading the feed...</div>";
        template = r#"<div>{{ items|length }} items</div>"#;

        pub fn mount(&mut self) {
            self.items = vec!["a".to_owned(), "b".to_owned()];
        }
    }
}

volt::component! {
    pub Inbox("inbox") {
        state {
            unread: u32 = 3,
        }

        title = "Inbox";
        template = r#"<div>{{ unread }} unread</div>"#;

        #[renderless]
        pub fn peek(&self) -> u32 {
            self.unread
        }
    }
}

volt::component! {
    /// The shape `make:volt --inline` writes.
    pub Blank("blank") {
        state {
        }

        template = r#"
            <div>
                {# Simplicity is the ultimate sophistication. #}
            </div>
        "#;

        pub fn mount(&mut self) {}
    }
}
