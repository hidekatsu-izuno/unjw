//! Resolved module visibility shared by the application and its dynamically compiled classes.

use std::collections::{BTreeMap, BTreeSet};

use lz4_flex::frame::{FrameDecoder, FrameEncoder, FrameInfo};
use serde::{Deserialize, Serialize};

pub const NATIVE_SECTION: &str = "unjw.module-native-access";
/// A class defined at run time must inherit the originating deployment's
/// policy, even though its own synthetic archive has no launcher options.
#[derive(Default, Deserialize, Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum NativeMode {
    Allow,
    #[default]
    Warn,
    Deny,
}

#[derive(Deserialize, Serialize)]
pub struct NativePolicy {
    #[serde(flatten)]
    pub grants: Targets,
    #[serde(default)]
    pub mode: NativeMode,
}

pub const MODULE_NAME: usize = 0;
pub const MODULE_LOADER: usize = 1;
pub const MODULE_ID: usize = 2;

pub type Catalogue = BTreeMap<String, BTreeMap<String, Package>>;
pub type Readability = BTreeMap<String, Targets>;

#[derive(Default, Deserialize, Serialize)]
pub struct Package {
    #[serde(default, skip_serializing_if = "Targets::is_empty")]
    pub exports: Targets,
    #[serde(default, skip_serializing_if = "Targets::is_empty")]
    pub opens: Targets,
}

#[derive(Default, Deserialize, Serialize)]
pub struct Targets {
    pub all: bool,
    pub unnamed: bool,
    pub named: BTreeSet<String>,
}

impl Targets {
    pub fn is_empty(&self) -> bool {
        !self.all && !self.unnamed && self.named.is_empty()
    }

    pub fn allows(&self, caller: Option<&str>) -> bool {
        self.all || caller.map_or(self.unnamed, |name| self.named.contains(name))
    }
}

/// Only the relations needed by the application are materialized. Images
/// defining classes at runtime retain all relations for future queries.
pub const GRAPH_SECTION: &str = "unjw.module-graph.lz4.v1";

#[derive(Default, Deserialize, Serialize)]
pub struct Graph {
    pub packages: Catalogue,
    pub reads: Readability,
    pub uses: BTreeMap<String, ServiceUses>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub service_parents: crate::java::compiler::classpath::services::ParentModules,
}

#[derive(Deserialize, Serialize)]
pub struct ServiceUses {
    pub automatic: bool,
    pub services: BTreeSet<String>,
}

impl Graph {
    pub fn encode(&self) -> anyhow::Result<Vec<u8>> {
        let info = FrameInfo::new()
            .block_checksums(true)
            .content_checksum(true);
        let mut encoder = FrameEncoder::with_frame_info(info, Vec::new());
        {
            use std::io::{BufWriter, Write};
            let mut writer = BufWriter::new(&mut encoder);
            serde_json::to_writer(&mut writer, self)?;
            writer.flush()?;
        }
        Ok(encoder.finish()?)
    }

    pub fn decode(bytes: &[u8]) -> anyhow::Result<Self> {
        // Decode incrementally without trusting a declared output size.
        let mut decoder = FrameDecoder::new(GraphInput(bytes));
        let graph = serde_json::from_reader(std::io::BufReader::new(&mut decoder))?;
        anyhow::ensure!(
            decoder.into_inner().0.is_empty(),
            "trailing module graph data"
        );
        Ok(graph)
    }
}

// FrameDecoder treats EOF at a block boundary as success. Require the end
// marker and checksum even when the JSON itself is already complete.
struct GraphInput<'a>(&'a [u8]);

impl std::io::Read for GraphInput<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.0.is_empty() && !buf.is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "truncated module graph",
            ));
        }
        self.0.read(buf)
    }
}

#[test]
fn graph_requires_complete_frame() -> anyhow::Result<()> {
    let bytes = Graph::default().encode()?;
    Graph::decode(&bytes)?;
    assert!(Graph::decode(&bytes[..bytes.len() - 8]).is_err());
    Ok(())
}

// Operations shared by the generated Module methods and the store's module graph.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
#[repr(i32)]
pub enum Update {
    Read,
    Export,
    Open,
    Use,
}
pub const ILLEGAL_CALLER: i32 = 1;
pub const UNKNOWN_PACKAGE: i32 = 2;
