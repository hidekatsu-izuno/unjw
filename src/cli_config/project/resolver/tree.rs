//! Render the winning paths after Maven version and scope mediation.
use super::*;

pub(super) type Tree = Vec<(Vec<usize>, String)>;

pub(super) fn label(key: &str, version: &str, dep: &Dependency) -> String {
    let scope = match dep.scope {
        Scope::Compile => "compile",
        Scope::Runtime => "runtime",
        Scope::Provided => "provided",
        Scope::Test => "test",
    };
    let mut label = format!("{key}:{version}");
    if let Some(kind) = &dep.kind
        && kind != "jar"
    {
        label.push_str(&format!(" [{kind}]"));
    }
    if let Some(classifier) = &dep.classifier {
        label.push_str(&format!(" [classifier={classifier}]"));
    }
    format!("{label} ({scope})")
}

fn render(mut nodes: Tree) -> String {
    if nodes.is_empty() {
        return "  (no dependencies)\n".to_owned();
    }
    nodes.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    // Sibling indices may have gaps after exclusions or conflict resolution.
    let mut last = HashMap::new();
    for (path, _) in &nodes {
        if let Some((index, parent)) = path.split_last() {
            last.insert(parent, *index);
        }
    }
    let mut output = String::new();
    for (path, label) in &nodes {
        for (depth, index) in path.iter().enumerate() {
            let end = last[&path[..depth]] == *index;
            output.push_str(match (depth + 1 == path.len(), end) {
                (true, true) => "└── ",
                (true, false) => "├── ",
                (false, true) => "    ",
                (false, false) => "│   ",
            });
        }
        output.push_str(label);
        output.push('\n');
    }
    output
}

pub(in crate::cli_config::project) fn tree(
    root: &Path,
    repositories: Option<Vec<String>>,
    deps: Dependencies,
    management: &Dependencies,
    project: &mut ProjectLock,
    graph: Graph,
    locked: bool,
    offline: bool,
) -> Result<String> {
    let mut resolver = open(
        root,
        repositories,
        project.take(graph, locked)?,
        locked,
        offline,
    )?;
    let mut nodes = Tree::new();
    resolver.resolve(deps, management, Some(&mut nodes))?;
    ensure!(
        !locked || resolver.previous == resolver.next,
        "{} needs an update",
        graph.label()
    );
    Ok(render(nodes))
}
