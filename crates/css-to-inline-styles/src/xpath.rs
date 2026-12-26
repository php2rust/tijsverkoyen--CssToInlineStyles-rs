//! `DOMXPath::query()` with no context node, over a dom-html
//! [`Document`]: the tree seen as XPath 1.0's data model for the
//! xpath-eval crate, which parses and evaluates the expression.
//!
//! libxml keeps the content of `<script>` and `<style>` as CDATA
//! sections, which XPath sees as text nodes; the document type node is not
//! on any axis.
//!
//! Upstream: none

use std::cell::Cell;
use std::cmp::Ordering;
use std::{iter, str};

use php2rs_compatibility_tools::dom_html::{Document, Kind, NodeId};
use xpath_eval::{EvaluationContext, ExpandedName, NodeKind, Value};

/// A document with each node's position in document order.
struct Tree<'a> {
    doc: &'a Document,
    /// Pre-order position, by node id; nodes out of the tree keep 0.
    order: Vec<usize>,
}

impl<'a> Tree<'a> {
    fn new(doc: &'a Document) -> Self {
        let mut order = vec![0; doc.nodes.len()];
        let mut next = 0;
        let mut stack = vec![0];
        while let Some(id) = stack.pop() {
            order[id] = next;
            next += 1;
            stack.extend(doc.children(id).iter().rev());
        }
        Self { doc, order }
    }

    /// The children XPath sees: all but the document type.
    fn children(&self, id: NodeId) -> impl Iterator<Item = NodeId> + 'a {
        let doc = self.doc;
        doc.children(id)
            .iter()
            .copied()
            .filter(move |&c| !matches!(doc.kind(c), Kind::DocumentType { .. }))
    }

    /// The text of the node's descendant text and CDATA nodes.
    fn text(&self, id: NodeId, out: &mut String) {
        match self.doc.kind(id) {
            Kind::Text(s) | Kind::Cdata(s) => out.push_str(s),
            Kind::Document | Kind::Element { .. } => {
                for c in self.doc.children(id) {
                    self.text(*c, out);
                }
            }
            _ => {}
        }
    }
}

/// A node: a tree node, or the `attribute`th attribute of an element.
#[derive(Clone, Copy)]
struct Node<'t, 'a> {
    tree: &'t Tree<'a>,
    id: NodeId,
    attribute: Option<usize>,
}

impl PartialEq for Node<'_, '_> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.attribute == other.attribute
    }
}

impl Eq for Node<'_, '_> {}

impl<'t, 'a> Node<'t, 'a> {
    const fn at(tree: &'t Tree<'a>, id: NodeId) -> Self {
        Self {
            tree,
            id,
            attribute: None,
        }
    }
}

impl<'t> xpath_eval::Node<'t> for Node<'t, '_> {
    fn kind(self) -> NodeKind {
        if self.attribute.is_some() {
            return NodeKind::Attribute;
        }
        match self.tree.doc.kind(self.id) {
            Kind::Document | Kind::DocumentType { .. } => NodeKind::Root,
            Kind::Element { .. } => NodeKind::Element,
            Kind::Text(_) | Kind::Cdata(_) => NodeKind::Text,
            Kind::Comment(_) => NodeKind::Comment,
            Kind::ProcessingInstruction { .. } => NodeKind::ProcessingInstruction,
        }
    }

    fn parent(self) -> Option<Self> {
        if self.attribute.is_some() {
            return Some(Self::at(self.tree, self.id));
        }
        self.tree
            .doc
            .parent(self.id)
            .map(|p| Self::at(self.tree, p))
    }

    fn children(self) -> impl Iterator<Item = Self> + 't {
        let tree = self.tree;
        let ids: Vec<NodeId> = if self.attribute.is_some() {
            Vec::new()
        } else {
            tree.children(self.id).collect()
        };
        ids.into_iter().map(move |c| Self::at(tree, c))
    }

    fn attributes(self) -> impl Iterator<Item = Self> + 't {
        let tree = self.tree;
        let id = self.id;
        let count = if self.attribute.is_some() {
            0
        } else {
            tree.doc.attributes(id).len()
        };
        (0..count).map(move |i| Self {
            tree,
            id,
            attribute: Some(i),
        })
    }

    fn namespaces(self) -> impl Iterator<Item = Self> + 't {
        iter::empty()
    }

    fn expanded_name(self) -> Option<ExpandedName> {
        let doc = self.tree.doc;
        let local_name = if let Some(i) = self.attribute {
            doc.attributes(self.id).get(i)?.name.clone()
        } else {
            match doc.kind(self.id) {
                Kind::Element { name, .. } => name.clone(),
                Kind::ProcessingInstruction { target, .. } => target.clone(),
                _ => return None,
            }
        };
        Some(ExpandedName {
            namespace_uri: None,
            local_name,
        })
    }

    fn string_value(self) -> String {
        let doc = self.tree.doc;
        if let Some(i) = self.attribute {
            // The values queried are the loaded document's, which the
            // parser keeps as UTF-8: only the `style` values written after
            // every query can hold other bytes, so nothing is replaced.
            return doc
                .attributes(self.id)
                .get(i)
                .map_or_else(String::new, |a| {
                    String::from_utf8_lossy(a.value()).into_owned()
                });
        }
        match doc.kind(self.id) {
            Kind::Comment(s) => s.clone(),
            Kind::ProcessingInstruction { data, .. } => data.clone().unwrap_or_default(),
            _ => {
                let mut out = String::new();
                self.tree.text(self.id, &mut out);
                out
            }
        }
    }

    fn document_order(self, other: Self) -> Ordering {
        let key = |n: Self| (n.tree.order[n.id], n.attribute.map_or(0, |i| i + 1));
        key(self).cmp(&key(other))
    }
}

/// `$xpath->query($expression)`: the elements it selects, in document
/// order; `None` where PHP's `query()` returns `false` (an expression
/// libxml does not compile or evaluate).
pub fn query_elements(doc: &Document, expression: &[u8]) -> Option<Vec<NodeId>> {
    let expression = str::from_utf8(expression).ok()?;
    let expr = xpath_eval::parse(expression).ok()?;
    let tree = Tree::new(doc);
    // libxml stops at a prefix that is not registered, when it comes to
    // the name test ("Undefined namespace prefix").
    let undefined = Cell::new(false);
    let namespaces = |prefix: &str| {
        if prefix == "xml" {
            return Some("http://www.w3.org/XML/1998/namespace".to_owned());
        }
        undefined.set(true);
        None
    };
    let mut context = EvaluationContext::new(Node::at(&tree, 0));
    context.namespaces = Some(&namespaces);
    let value = xpath_eval::evaluate(&expr, &context).ok()?;
    if undefined.get() {
        return None;
    }
    let Value::NodeSet(nodes) = value else {
        return Some(Vec::new());
    };
    Some(
        nodes
            .into_iter()
            .filter(|n| n.attribute.is_none() && matches!(doc.kind(n.id), Kind::Element { .. }))
            .map(|n| n.id)
            .collect(),
    )
}
