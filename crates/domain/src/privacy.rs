//! The privacy policy (`docs/store/privacy-policy*.md`) as a web page beside
//! the game (#593): `examples/privacy.rs` writes it after a web build, and
//! Settings links to it. Neither happens while the policy still has a blank
//! (`[…]`) for the owner to fill, so a draft never goes public.

use crate::daily::GAME_ADDRESS;
use crate::lexicon::Lang;

const EN: &str = include_str!("../../../docs/store/privacy-policy.md");
const TR: &str = include_str!("../../../docs/store/privacy-policy-tr.md");

/// Where players write to: the policy names it, and Settings opens a mail to
/// it.
pub const CONTACT: &str = "alazdragonbond@gmail.com";

/// A new mail to [`CONTACT`], as an address a device opens. Its subject names
/// the `version` played, so that a report of a bug does.
pub fn contact_mail(version: &str) -> String {
    format!("mailto:{CONTACT}?subject=Alazar%20{version}")
}

/// Whether the policy is finished in every language: no blank is left.
pub const READY: bool = !has_blank(EN) && !has_blank(TR);

const fn has_blank(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'[' {
            return true;
        }
        i += 1;
    }
    false
}

/// The page's file, beside the game's own page.
pub const fn file(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "privacy.html",
        Lang::Tr => "privacy-tr.html",
    }
}

/// Where the page is on the web.
pub fn address(lang: Lang) -> String {
    format!("{GAME_ADDRESS}{}", file(lang))
}

/// The whole page.
pub fn page(lang: Lang) -> String {
    let (code, policy, other, other_name) = match lang {
        Lang::En => ("en", EN, Lang::Tr, "Türkçe"),
        Lang::Tr => ("tr", TR, Lang::En, "English"),
    };
    let title = policy.lines().next().unwrap_or_default().trim_start_matches("# ");
    format!(
        "<!DOCTYPE html>\n<html lang=\"{code}\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n\
         <style>body{{max-width:42rem;margin:0 auto;padding:1.5rem;font:1rem/1.6 system-ui,sans-serif;\
         color:#ece3cf;background:#16131f}}h1,h2{{line-height:1.25;color:#f5a623}}a{{color:#ffd27a}}</style>\n\
         </head>\n<body>\n<p><a href=\"{}\">{other_name}</a></p>\n{}</body>\n</html>\n",
        inline(title),
        file(other),
        body(policy),
    )
}

/// The Markdown the policy uses, as HTML: headings, paragraphs, `-` lists,
/// `**bold**` and `*italic*`.
fn body(markdown: &str) -> String {
    let markdown = markdown.replace("\r\n", "\n");
    let mut html = String::new();
    for block in markdown.split("\n\n").map(str::trim).filter(|block| !block.is_empty()) {
        if let Some(heading) = block.strip_prefix("## ") {
            html += &format!("<h2>{}</h2>\n", inline(heading));
        } else if let Some(heading) = block.strip_prefix("# ") {
            html += &format!("<h1>{}</h1>\n", inline(heading));
        } else if let Some(items) = block.strip_prefix("- ") {
            html += "<ul>\n";
            for item in items.split("\n- ") {
                html += &format!("<li>{}</li>\n", inline(item));
            }
            html += "</ul>\n";
        } else {
            html += &format!("<p>{}</p>\n", inline(block));
        }
    }
    html
}

fn inline(text: &str) -> String {
    let safe = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    paired(&paired(&safe, "**", "strong"), "*", "em")
}

/// Every second `mark` closes the `tag` the one before it opened.
fn paired(text: &str, mark: &str, tag: &str) -> String {
    let mut html = String::new();
    for (i, part) in text.split(mark).enumerate() {
        if i > 0 {
            html += &if i % 2 == 1 { format!("<{tag}>") } else { format!("</{tag}>") };
        }
        html += part;
    }
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blank_keeps_the_policy_off_the_web() {
        assert!(has_blank("made by [developer name]"));
        assert!(!has_blank("made by a studio"));
        assert_eq!(has_blank(EN), has_blank(TR), "both languages are filled in together");
        // Once it is ready, nothing in it calls it a draft.
        assert!(!READY || !(EN.contains("Draft") || TR.contains("Taslak")));
    }

    #[test]
    fn the_policy_names_the_address_the_settings_write_to() {
        assert!(EN.contains(CONTACT) && TR.contains(CONTACT));
        assert_eq!(
            contact_mail("v0.9.0-build.512"),
            "mailto:alazdragonbond@gmail.com?subject=Alazar%20v0.9.0-build.512"
        );
    }

    #[test]
    fn the_page_keeps_the_policy_s_form() {
        let html = body("# A & B\n\nOne *two*\nthree.\n\n- **x** is\n  long\n- y\n\n## End");
        assert_eq!(
            html,
            "<h1>A &amp; B</h1>\n<p>One <em>two</em>\nthree.</p>\n<ul>\n<li><strong>x</strong> is\n  long</li>\n\
             <li>y</li>\n</ul>\n<h2>End</h2>\n"
        );
        for lang in Lang::ALL {
            let page = page(lang);
            assert!(!page.contains("**") && !page.contains("## "), "{lang:?}: Markdown left in the page");
            for tag in ["strong", "em", "li", "p"] {
                let count = |mark: String| page.matches(&mark).count();
                assert_eq!(count(format!("<{tag}>")), count(format!("</{tag}>")), "{lang:?}: {tag}");
            }
        }
        assert_eq!(address(Lang::Tr), "https://enceladus-py.github.io/emberbound/privacy-tr.html");
    }
}
