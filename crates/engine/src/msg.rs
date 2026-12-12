//! A message a command shows the person: the English sentence it is written in, and the values that
//! sentence fills in.
//!
//! English is the key, as it is for every string in the app: the sentence itself, with `{name}`
//! where its values go, is what a catalog is asked for. A key nobody has translated still shows the
//! English, so a message never disappears; what the values add is that a translated template can put
//! them where its own language puts them, in any order.

use std::fmt::Display;

/// The key and values of one line of the command history, kept beside the English line so the
/// window can show that line in the language the person chose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyedLine {
    pub key: String,
    pub values: Vec<(String, String)>,
}

/// One line of the command history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// The English sentence, with the same `{name}` placeholders a translation writes.
    english: String,
    values: Vec<(String, String)>,
}

impl Message {
    /// A message in the English the app is written in; the sentence is its key.
    pub fn new(english: impl Into<String>) -> Message {
        Message { english: english.into(), values: Vec::new() }
    }

    /// A message with nothing to fill in, which is what every command that echoes a finished line
    /// produces.
    pub fn plain(english: impl Into<String>) -> Message {
        Message::new(english)
    }

    /// A value the sentence fills in, by the name its template writes in braces. The name is owned so
    /// a command that builds a message from a result's JSON arguments can use names it only knows at
    /// run time; a literal `&str` still works, which is every call site in the engine.
    #[must_use]
    pub fn with(mut self, name: impl Into<String>, value: impl Display) -> Message {
        self.values.push((name.into(), value.to_string()));
        self
    }

    /// What a catalog is asked for: the English sentence itself.
    pub fn lookup_key(&self) -> &str {
        &self.english
    }

    /// The values, by name, for a caller that translates on its own side (the window does).
    pub fn values(&self) -> &[(String, String)] {
        &self.values
    }

    /// The values as the object a command's result carries, so a consumer can rebuild the message.
    pub fn args_json(&self) -> serde_json::Value {
        serde_json::Value::Object(self.values.iter().map(|(n, v)| (n.clone(), serde_json::Value::String(v.clone()))).collect())
    }

    /// The key and values to keep beside the English line, or `None` when there is nothing to fill
    /// in and the line is its own key.
    pub fn keyed(&self) -> Option<KeyedLine> {
        (!self.values.is_empty()).then(|| KeyedLine { key: self.english.clone(), values: self.values.clone() })
    }

    /// The message in English, values filled in: what automation, the CLI and a test read.
    pub fn text(&self) -> String {
        fill(&self.english, &self.values)
    }

    /// The message as `translate` renders it, or in English when it does not know the sentence.
    pub fn render(&self, translate: impl Fn(&str) -> Option<String>) -> String {
        match translate(self.lookup_key()) {
            Some(template) => fill(&template, &self.values),
            None => self.text(),
        }
    }
}

/// `template` with each `{name}` replaced by its value. A brace with no value stays as written, and
/// an inserted value is never looked up again, so a name containing braces survives.
fn fill(template: &str, values: &[(String, String)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some((before, tail)) = rest.split_once('{') {
        out.push_str(before);
        let Some((name, after)) = tail.split_once('}') else {
            out.push('{');
            rest = tail;
            break;
        };
        match values.iter().find(|(n, _)| n == name) {
            Some((_, value)) => out.push_str(value),
            None => {
                out.push('{');
                out.push_str(name);
                out.push('}');
            }
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

/// A command's reply, carrying the English `message` it has always carried and, beside it, the key
/// and values it was built from, so the window can show the same line in the person's language. Both
/// come from the one [`Message`], so the English a consumer reads cannot drift from the key.
pub fn message_json(m: &Message) -> serde_json::Value {
    serde_json::json!({
        "message": m.text(),
        "messageKey": m.lookup_key(),
        "messageArgs": m.args_json(),
    })
}

/// A command's reply for a message of several lines, one [`Message`] per line: the English joined
/// with newlines exactly as it reads today, and the key and values of each line beside it. A result
/// that is several lines cannot carry one key, because each line fills its own values.
pub fn messages_json(messages: &[Message]) -> serde_json::Value {
    let english: Vec<String> = messages.iter().map(Message::text).collect();
    let keys: Vec<serde_json::Value> =
        messages.iter().map(|m| serde_json::json!({ "key": m.lookup_key(), "args": m.args_json() })).collect();
    serde_json::json!({ "message": english.join("\n"), "messageKeys": keys })
}

#[cfg(test)]
mod tests {
    use super::Message;

    #[test]
    fn the_english_sentence_fills_its_values() {
        let m = Message::new("Object {handle} was left as it was ({reason}).").with("handle", "2A").with("reason", "loop 0 crosses itself");
        assert_eq!(m.text(), "Object 2A was left as it was (loop 0 crosses itself).");
        assert_eq!(m.lookup_key(), "Object {handle} was left as it was ({reason}).");
    }

    #[test]
    fn a_translated_sentence_renders_its_template_and_an_unknown_one_renders_english() {
        let m = Message::new("Object {handle} was left as it was.").with("handle", "2A");
        let arabic = m.render(|key| (key == "Object {handle} was left as it was.").then(|| "الكائن {handle} اتساب زي ما هو.".to_string()));
        assert_eq!(arabic, "الكائن 2A اتساب زي ما هو.");
        let english = m.render(|_| None);
        assert_eq!(english, "Object 2A was left as it was.");
    }

    #[test]
    fn a_plain_message_is_its_own_key_and_carries_nothing_to_fill() {
        let m = Message::plain("3 Region(s) created.");
        assert_eq!(m.lookup_key(), "3 Region(s) created.");
        assert_eq!(m.render(|_| None), "3 Region(s) created.");
        assert_eq!(m.render(|_| Some("اتعملوا 3 منطقة.".to_string())), "اتعملوا 3 منطقة.");
        assert!(m.keyed().is_none(), "nothing to fill in, so the line is its own key");
    }

    #[test]
    fn a_brace_with_no_value_stays_as_written() {
        let m = Message::new("A {n} and {m}").with("n", 3);
        assert_eq!(m.text(), "A 3 and {m}");
    }
}
