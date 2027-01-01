//! Generate the sidecar XML from the same help used by xlAutoOpen.

#[path = "../function_help.rs"]
mod function_help;

use function_help::{validate_registrations, REGISTRATIONS};
use std::fmt::Write;
use std::fs;

fn escape_xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn intellisense_xml() -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
         <IntelliSense xmlns=\"http://schemas.excel-dna.net/intellisense/1.0\">\n  <FunctionInfo>\n",
    );
    for info in REGISTRATIONS {
        writeln!(
            xml,
            "    <Function Name=\"{}\" Description=\"{}\">",
            escape_xml(info.name),
            escape_xml(info.description)
        )
        .unwrap();
        for arg in info.arguments {
            let name = if arg.optional {
                format!("[{}]", arg.name)
            } else {
                arg.name.to_owned()
            };
            writeln!(
                xml,
                "      <Argument Name=\"{}\" Description=\"{}\" />",
                escape_xml(&name),
                escape_xml(arg.description)
            )
            .unwrap();
        }
        xml.push_str("    </Function>\n");
    }
    xml.push_str("  </FunctionInfo>\n</IntelliSense>\n");
    xml
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let output = args
        .next()
        .ok_or("Usage: generate-intellisense <output.IntelliSense.xml>")?;
    if args.next().is_some() {
        return Err("Usage: generate-intellisense <output.IntelliSense.xml>".into());
    }
    validate_registrations()?;
    fs::write(output, intellisense_xml())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xml_has_every_function_and_argument() {
        let xml = intellisense_xml();
        assert_eq!(xml.matches("<Function Name=").count(), REGISTRATIONS.len());
        assert_eq!(
            xml.matches("<Argument Name=").count(),
            REGISTRATIONS
                .iter()
                .map(|f| f.arguments.len())
                .sum::<usize>()
        );
        for info in REGISTRATIONS {
            assert!(xml.contains(&format!(
                "<Function Name=\"{}\" Description=\"{}\">",
                escape_xml(info.name),
                escape_xml(info.description)
            )));
            for arg in info.arguments {
                let name = if arg.optional {
                    format!("[{}]", arg.name)
                } else {
                    arg.name.to_owned()
                };
                assert!(xml.contains(&format!(
                    "<Argument Name=\"{}\" Description=\"{}\" />",
                    escape_xml(&name),
                    escape_xml(arg.description)
                )));
            }
        }
        assert!(xml.contains("Name=\"[delta_t]\""));
    }

    #[test]
    fn xml_attribute_escaping() {
        assert_eq!(escape_xml("&<>\"'"), "&amp;&lt;&gt;&quot;&apos;");
        assert_eq!(escape_xml("温度 ΔT"), "温度 ΔT");
    }
}
