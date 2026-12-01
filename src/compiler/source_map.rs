/// UTF-8 byte offsets into the source text, with an exclusive end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SourceSpan {
    pub(crate) start: usize,
    pub(crate) end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceLocation {
    pub(crate) file: String,
    pub(crate) line: usize,
    pub(crate) column: usize,
}

/// Position of an instruction in the source.
#[derive(Clone, Copy)]
pub(crate) struct InstructionSource {
    // index into SourceMap::files
    file: usize,
    span: SourceSpan,
}

/// Immutable source file to have the correct file state.
#[derive(Clone)]
pub(crate) struct SourceFile {
    name: String,
    text: String,
}

#[derive(Clone)]
pub(crate) struct SourceMap {
    files: Vec<SourceFile>,
    instructions: Vec<Option<InstructionSource>>,
    disabled: bool,
}

impl SourceMap {
    pub(crate) fn new(disabled: bool) -> Self {
        Self {
            files: vec![],
            instructions: vec![],
            disabled,
        }
    }

    pub(crate) fn clear(&mut self) {
        if self.disabled {
            return;
        }
        self.files = vec![];
        self.instructions = vec![];
    }

    pub(crate) fn add_file(&mut self, file: &str, code: &str) {
        if self.disabled {
            return;
        }
        self.files.push(SourceFile {
            name: file.to_string(),
            text: code.to_string(),
        });
    }

    /// Map instructions that do not already have a more specific source span.
    pub(crate) fn map_instructions(
        &mut self,
        start: usize,
        end: usize,
        file: usize,
        span: SourceSpan,
    ) {
        if self.disabled {
            return;
        }
        if self.instructions.len() < end {
            self.instructions.resize_with(end, || None);
        }
        for entry in &mut self.instructions[start..end] {
            if entry.is_none() {
                *entry = Some(InstructionSource { file, span });
            }
        }
    }

    /// Return source location for a instruction.
    pub(crate) fn location(&self, instruction: usize) -> Option<SourceLocation> {
        if self.disabled {
            return None;
        }
        let entry = self.instructions.get(instruction)?.as_ref()?;
        let file = self.files.get(entry.file)?;
        let prefix = file.text.get(..entry.span.start)?;
        let line = prefix.bytes().filter(|b| *b == b'\n').count() + 1;
        let column = prefix.rsplit('\n').next()?.chars().count() + 1;
        Some(SourceLocation {
            file: file.name.to_string(),
            line,
            column,
        })
    }
}
