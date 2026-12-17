//! Model metadata validation. No trained model is bundled with the foundation.
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelManifest {
    pub id: String,
    pub version: String,
    pub artifact: String,
    pub sha256: String,
    pub input_name: String,
    pub input_shape: Vec<usize>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ManifestError {
    #[error("model identifiers and input name must not be empty")]
    EmptyIdentity,
    #[error("the artifact must be a relative .onnx path without traversal")]
    InvalidArtifact,
    #[error("sha256 must contain exactly 64 hexadecimal characters")]
    InvalidChecksum,
    #[error("input dimensions must be nonzero and fit in memory indexing")]
    InvalidShape,
}

impl ModelManifest {
    pub fn validate(&self) -> Result<(), ManifestError> {
        if [&self.id, &self.version, &self.input_name]
            .iter()
            .any(|s| s.trim().is_empty())
        {
            return Err(ManifestError::EmptyIdentity);
        }
        if !self.artifact.ends_with(".onnx")
            || self.artifact.starts_with('/')
            || self.artifact.contains(':')
            || self.artifact.contains('\\')
            || self.artifact.split('/').any(|s| s == ".." || s.is_empty())
        {
            return Err(ManifestError::InvalidArtifact);
        }
        if self.sha256.len() != 64 || !self.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ManifestError::InvalidChecksum);
        }
        if self.input_shape.is_empty()
            || self.input_shape.contains(&0)
            || self
                .input_shape
                .iter()
                .try_fold(1usize, |n, d| n.checked_mul(*d))
                .is_none()
        {
            return Err(ManifestError::InvalidShape);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> ModelManifest {
        ModelManifest {
            id: "test".into(),
            version: "1".into(),
            artifact: "artifacts/test.onnx".into(),
            sha256: "a".repeat(64),
            input_name: "input".into(),
            input_shape: vec![1, 4],
        }
    }

    #[test]
    fn validates_a_relative_model_contract() {
        assert_eq!(manifest().validate(), Ok(()));
    }

    #[test]
    fn rejects_unsafe_paths_and_invalid_tensor_metadata() {
        for path in [
            "../model.onnx",
            "/model.onnx",
            "https://example.com/model.onnx",
            "a\\model.onnx",
        ] {
            assert_eq!(
                ModelManifest {
                    artifact: path.into(),
                    ..manifest()
                }
                .validate(),
                Err(ManifestError::InvalidArtifact)
            );
        }
        assert_eq!(
            ModelManifest {
                input_shape: vec![usize::MAX, 2],
                ..manifest()
            }
            .validate(),
            Err(ManifestError::InvalidShape)
        );
        assert_eq!(
            ModelManifest {
                sha256: "x".repeat(64),
                ..manifest()
            }
            .validate(),
            Err(ManifestError::InvalidChecksum)
        );
    }
}
