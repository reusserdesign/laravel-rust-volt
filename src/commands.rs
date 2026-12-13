//! `make:volt`.

use laravel::console::{Console, clap};
use livewire::commands::{Names, next_steps, register, write_file};

use crate::VoltConfig;

/// Create a new Volt component.
#[derive(clap::Parser)]
#[command(name = "make:volt")]
pub struct MakeVolt {
    /// The component's name, such as `posts.create`.
    name: String,
    /// Put the template in the component instead of a view.
    #[arg(long)]
    inline: bool,
    /// Also write a test for the component.
    #[arg(long)]
    test: bool,
    /// Overwrite files that exist.
    #[arg(long)]
    force: bool,
}

#[laravel::console::command]
impl MakeVolt {
    async fn handle(self, console: &mut Console) -> laravel::Result<u8> {
        let config = laravel::config().section::<VoltConfig>().clone();
        let names = Names::parse(&self.name)?;
        let base = laravel::config().app.base_path.clone();
        let directory = config.components_path.clone();
        let view = if config.view_path.is_empty() {
            names.name.clone()
        } else {
            format!("{}.{}", config.view_path, names.name)
        };

        let component_path = format!("{directory}/{}.rs", names.module);
        if !write_file(
            console,
            &base,
            &component_path,
            &source(&names, &view, self.inline),
            self.force,
        )? {
            return Ok(1);
        }
        if !self.inline {
            let view_path = format!("resources/views/{}.html", view.replace('.', "/"));
            write_file(console, &base, &view_path, VIEW, self.force)?;
        }
        if self.test {
            let test_path = format!("tests/volt_{}.rs", names.module);
            write_file(console, &base, &test_path, &test_source(&names), self.force)?;
        }
        register(
            &base,
            &directory,
            &names.module,
            &format!("{}::{}::definition()", names.module, names.type_name),
        )?;
        next_steps(console, &base, &directory);
        Ok(0)
    }
}

const VIEW: &str = "<div>\n    {# Simplicity is the ultimate sophistication. #}\n</div>\n";

fn source(names: &Names, view: &str, inline: bool) -> String {
    let render = if inline {
        "        template = r#\"\n            <div>\n                {# Simplicity is the ultimate sophistication. #}\n            </div>\n        \"#;".to_owned()
    } else {
        format!("        view = \"{view}\";")
    };
    format!(
        r#"volt::component! {{
    /// The `{name}` component.
    pub {ty}("{name}") {{
        state {{
        }}

{render}

        pub fn mount(&mut self) {{}}
    }}
}}
"#,
        name = names.name,
        ty = names.type_name,
    )
}

fn test_source(names: &Names) -> String {
    format!(
        r#"use laravel::testing::prelude::*;

#[laravel::test]
async fn the_{module}_component_renders(app: Application) {{
    volt::testing::test(&app, "{name}").await.assert_status(200);
}}
"#,
        module = names.module,
        name = names.name,
    )
}
