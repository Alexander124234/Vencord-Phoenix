use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginManifest {
    pub name: String,
    pub description: Option<String>,
    pub version: Option<String>,
    pub author: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestError(pub String);

impl fmt::Display for ManifestError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ManifestError {}

impl PluginManifest {
    pub fn parse(source: &str) -> Result<Self, ManifestError> {
        let mut name = None;
        let mut description = None;
        let mut version = None;
        let mut author = None;
        let mut in_block_comment = false;

        for line in source.lines() {
            let mut line = line.trim();

            if in_block_comment {
                let Some((_, rest)) = line.split_once("*/") else {
                    continue;
                };
                in_block_comment = false;
                line = rest.trim();
            }

            if line.is_empty() {
                continue;
            }

            if line.starts_with("/*") {
                let Some((_, rest)) = line.split_once("*/") else {
                    in_block_comment = true;
                    continue;
                };
                line = rest.trim();
            }

            if line.is_empty() {
                continue;
            }

            let Some(comment) = line.strip_prefix("//") else {
                break;
            };

            let comment = comment.trim();
            let Some(tag) = comment.strip_prefix('@') else {
                continue;
            };

            let mut parts = tag.splitn(2, char::is_whitespace);
            let key = parts.next().unwrap_or_default();
            let value = parts.next().unwrap_or_default().trim();

            if value.is_empty() {
                continue;
            }

            match key {
                "name" => name = Some(value.to_owned()),
                "description" => description = Some(value.to_owned()),
                "version" => version = Some(value.to_owned()),
                "author" => author = Some(value.to_owned()),
                _ => {}
            }
        }

        let name = name
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| ManifestError("missing required // @name metadata".to_owned()))?;

        if name.len() > 80 {
            return Err(ManifestError("plugin name exceeds 80 bytes".to_owned()));
        }

        Ok(Self {
            name,
            description,
            version,
            author,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_leading_metadata() {
        let manifest = PluginManifest::parse(
            "// @name Clear URLs\n// @description Cleans tracking parameters\n// @version 0.1.0\n// @author Vencord Phoenix\n\nVencordPhoenix.registerPlugin({});",
        )
        .unwrap();

        assert_eq!(manifest.name, "Clear URLs");
        assert_eq!(
            manifest.description.as_deref(),
            Some("Cleans tracking parameters")
        );
        assert_eq!(manifest.version.as_deref(), Some("0.1.0"));
        assert_eq!(manifest.author.as_deref(), Some("Vencord Phoenix"));
    }

    #[test]
    fn skips_a_leading_block_license_header() {
        let manifest = PluginManifest::parse(
            "/*\n * SPDX-License-Identifier: GPL-3.0-or-later\n */\n// @name After Header\nplugin();",
        )
        .unwrap();

        assert_eq!(manifest.name, "After Header");
    }

    #[test]
    fn rejects_missing_name() {
        let error =
            PluginManifest::parse("// @description No name\nconsole.log('test');").unwrap_err();

        assert!(error.to_string().contains("@name"));
    }

    #[test]
    fn stops_reading_metadata_at_code() {
        let manifest =
            PluginManifest::parse("// @name Before Code\nconst value = 1;\n// @author Ignored")
                .unwrap();

        assert_eq!(manifest.author, None);
    }
}
