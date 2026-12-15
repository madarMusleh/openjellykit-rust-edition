#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToolId {
    JsonFormatter,
    Base64Codec,
    ReverseText,
    TextAnalyzer,
    Sha256,
}

#[derive(Clone, Copy)]
pub struct Tool {
    pub id: ToolId,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub original_route: &'static str,
}

pub const TOOLS: [Tool; 5] = [
    Tool {
        id: ToolId::JsonFormatter,
        name: "JSON Formatter",
        category: "Text & Code",
        description: "Format and validate JSON locally.",
        original_route: "code/json-formatter",
    },
    Tool {
        id: ToolId::Base64Codec,
        name: "Base64 Encoder / Decoder",
        category: "Text & Code",
        description: "Encode UTF-8 text or decode Base64 data.",
        original_route: "code/base64",
    },
    Tool {
        id: ToolId::ReverseText,
        name: "Reverse Text",
        category: "Text & Code",
        description: "Reverse characters or word order while preserving emoji and line breaks.",
        original_route: "text/reverse-text",
    },
    Tool {
        id: ToolId::TextAnalyzer,
        name: "Text Quick Stats",
        category: "Text & Code",
        description: "Count words, characters, lines, and bytes.",
        original_route: "text/text-analyzer",
    },
    Tool {
        id: ToolId::Sha256,
        name: "SHA-256 Checksum",
        category: "Security",
        description: "Calculate a SHA-256 digest for text or a local file.",
        original_route: "security/hash-generator",
    },
];

pub fn categories() -> Vec<&'static str> {
    let mut result = Vec::new();
    for tool in TOOLS {
        if !result.contains(&tool.category) {
            result.push(tool.category);
        }
    }
    result
}
