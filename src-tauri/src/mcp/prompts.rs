//! The request templates the connector publishes (MCP§5): the user picks one
//! in their assistant's application, and the questions to ask travel in the
//! request itself rather than in the instructions, which a model may skim.

use rmcp::model::{GetPromptResult, JsonObject, Prompt, PromptArgument, PromptMessage, Role};

struct Template {
    name: &'static str,
    title: &'static str,
    description: &'static str,
    /// The one optional argument: what the user already knows they want.
    argument: (&'static str, &'static str),
    /// Withheld with the championships (MCP§3).
    championship: bool,
    /// The request, `{}` standing for the argument (or nothing).
    text: &'static str,
}

const TEMPLATES: &[Template] = &[
    Template {
        name: "historical_championship",
        title: "Create a historical championship",
        description: "A period championship from the cars and tracks installed, with the questions that change the season asked first.",
        argument: ("subject", "The series and season, e.g. F1 1991"),
        championship: true,
        text: "I want a historical championship in Assetto Corsa{}. Before drafting it, ask me in one \
short message what I have not said among: the series and season; race length (the real distance, \
or a fraction of it); weather (the real weather of each round's date, or a chosen one); liveries; \
AI strength; damage, fuel consumption and tyre wear. If I tell you to choose, choose. Then read my \
library with Pit Box's tools, build the calendar and the entry list from what is installed, take the \
season's built-in ruleset with its recommended settings (or tell me none matches), and save it with \
create_championship_draft. Tell me what you left to the defaults, repeat every warning, and \
sum the season up in one sentence.",
    },
    Template {
        name: "quick_race",
        title: "Quick race",
        description: "A single race from the library, proposed straight away and saved as a session.",
        argument: ("request", "What you have in mind, e.g. GT3 at Spa"),
        championship: false,
        text: "Set up a quick race in Assetto Corsa{}. Ask me nothing unless you have nothing to go \
on: pick the car and the track from my library with Pit Box's tools, choose the length, AI \
strength, field, weather and start time yourself, and save it with create_saved_session. Then tell \
me what you chose, what you left to the defaults, and repeat every warning.",
    },
];

fn offered(championships: bool) -> impl Iterator<Item = &'static Template> {
    TEMPLATES.iter().filter(move |t| championships || !t.championship)
}

pub fn list(championships: bool) -> Vec<Prompt> {
    offered(championships)
        .map(|t| {
            let argument = PromptArgument::new(t.argument.0)
                .with_description(t.argument.1)
                .with_required(false);
            Prompt::new(t.name, Some(t.description), Some(vec![argument])).with_title(t.title)
        })
        .collect()
}

/// The request `name` stands for, its argument filled in; `None` for a name
/// the connector does not publish.
pub fn get(name: &str, arguments: Option<&JsonObject>, championships: bool) -> Option<GetPromptResult> {
    let t = offered(championships).find(|t| t.name == name)?;
    let given = arguments
        .and_then(|a| a.get(t.argument.0))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let text = t
        .text
        .replace("{}", &given.map(|s| format!(": {s}")).unwrap_or_default());
    Some(GetPromptResult::new(vec![PromptMessage::new_text(Role::User, text)]).with_description(t.description))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// MCP§5: each published template fills in its argument, and works
    /// without it.
    #[test]
    fn a_template_fills_in_its_argument() {
        let args: JsonObject = serde_json::from_str(r#"{"subject":" F1 1991 "}"#).unwrap();
        let with = get("historical_championship", Some(&args), true).expect("published");
        let without = get("historical_championship", None, true).expect("published");
        let text = |r: &GetPromptResult| serde_json::to_string(&r.messages).unwrap();
        assert!(
            text(&with).contains("championship in Assetto Corsa: F1 1991."),
            "{}",
            text(&with)
        );
        assert!(
            text(&without).contains("championship in Assetto Corsa."),
            "nothing dangling"
        );
        assert!(get("unknown", None, true).is_none());
        assert_eq!(list(true).len(), TEMPLATES.len());
    }

    /// MCP§3: without the championships, only the quick race is published.
    #[test]
    fn without_championships_their_template_is_withheld() {
        let names: Vec<String> = list(false).into_iter().map(|p| p.name.to_string()).collect();
        assert_eq!(names, ["quick_race"]);
        assert!(
            get("historical_championship", None, false).is_none(),
            "nor served by name"
        );
    }

    /// A template names the tool it ends with: a renamed tool must not leave
    /// it pointing at nothing.
    #[test]
    fn every_tool_a_template_names_exists() {
        let tools: Vec<&str> = crate::mcp::tools::tools().iter().map(|t| t.name).collect();
        for t in TEMPLATES {
            for word in t.text.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
                if word.starts_with("create_") {
                    assert!(tools.contains(&word), "{} names {word}", t.name);
                }
            }
        }
    }
}
