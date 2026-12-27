//! What the diagram's author should change, shown above the diagram.

/// The lines of one warning (PlantUML's `Warning`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Warning(pub(crate) Vec<String>);

impl Warning {
    pub(crate) fn new<S: Into<String>, const N: usize>(lines: [S; N]) -> Self {
        Self(lines.map(Into::into).to_vec())
    }
}

/// Distinct warnings in the order they came (PlantUML's `PreprocessingArtifact`).
#[derive(Clone, Debug, Default)]
pub(crate) struct Warnings(Vec<Warning>);

impl Warnings {
    pub(crate) fn add(&mut self, warning: Warning) {
        if !self.0.contains(&warning) {
            self.0.push(warning);
        }
    }

    pub(crate) fn as_slice(&self) -> &[Warning] {
        &self.0
    }
}
