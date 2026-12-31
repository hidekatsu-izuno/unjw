//! Servlet deployment metadata read from classfile annotations.

use std::collections::HashMap;

use crate::wasm::archive_runtime::MultipartConfig;

use super::descriptor::Registration;

#[derive(Default)]
pub(super) struct DeploymentAnnotations {
    pub websocket_candidates: bool,
    pub resource_lookups: Vec<(String, String, Option<String>)>,
    pub data_sources: Vec<crate::java::classfile::RuntimeAnnotation>,
    pub servlets: Vec<AnnotatedServlet>,
    pub filters: Vec<AnnotatedFilter>,
    pub listeners: Vec<String>,
    pub roles: HashMap<String, Vec<String>>,
    pub run_as: HashMap<String, String>,
    pub multipart: HashMap<String, MultipartConfig>,
}

pub(super) struct AnnotatedServlet {
    pub registration: Registration,
    pub paths: Vec<String>,
}

pub(super) struct AnnotatedFilter {
    pub registration: Registration,
    pub paths: Vec<String>,
    pub servlets: Vec<String>,
    pub dispatchers: u8,
}
