use std::collections::BTreeMap;
use std::fmt::Debug;
use std::fs::read_to_string;

use marc21::QueryOptions;
use marc21::matcher::RecordMatcher;
use serde::Deserialize;
use sophia::api::dataset::MutableDataset;
use sophia::api::graph::{Graph, MutableGraph};
use sophia::api::ns::Namespace;
use sophia::api::serializer::{QuadSerializer, TripleSerializer};
use sophia::api::term::SimpleTerm;
use sophia::api::triple::Triple;
use sophia::c14n;
use sophia::inmem::dataset::LightDataset;
use sophia::inmem::graph::LightGraph;
use sophia::turtle::serializer::nq::{NQuadsConfig, NQuadsSerializer};
use sophia::turtle::serializer::nt::{
    NTriplesConfig, NTriplesSerializer,
};
use sophia::turtle::serializer::turtle::{
    TurtleConfig, TurtleSerializer,
};

use crate::commands::skosify::Format;
use crate::commands::skosify::collection::Collections;
use crate::commands::skosify::concept::Concept;
use crate::commands::skosify::uri::Uri;
use crate::commands::skosify::utils::{
    default_rdf_ns, default_skos_ns,
};
use crate::prelude::*;
use crate::unicode::NormalizationForm;
use crate::utils::Writer;

fn graph_to_dataset(g: &LightGraph) -> Result<LightDataset, CliError> {
    let mut dataset = LightDataset::new();

    for triple in g.triples() {
        let t = triple.unwrap();
        dataset
            .insert(t.s(), t.p(), t.o(), None::<&SimpleTerm>)
            .map_err(|err| CliError::Rdf(err.to_string()))?;
    }

    Ok(dataset)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct SkosGraph {
    scope: Option<RecordMatcher>,
    uri: Uri,

    /// Whether to make extra effort to produce pretty output or not.
    #[serde(default)]
    pretty: bool,

    translit: Option<NormalizationForm>,

    #[serde(default, rename = "concept")]
    groups: BTreeMap<String, Concept>,

    #[serde(default)]
    collections: BTreeMap<String, Collections>,

    #[serde(skip, default = "default_rdf_ns")]
    rdf_ns: Namespace<&'static str>,

    #[serde(skip, default = "default_skos_ns")]
    skos_ns: Namespace<&'static str>,

    #[serde(skip)]
    graph: LightGraph,
}

impl SkosGraph {
    /// Creates a new SkosGraph from a config file.
    pub(crate) fn from_path<P>(path: P) -> Result<Self, CliError>
    where
        P: AsRef<std::path::Path>,
    {
        let content: String = read_to_string(path)?;
        let mut graph: Self = toml::de::from_str(&content)?;
        graph.graph = LightGraph::new();

        Ok(graph)
    }

    pub(crate) fn process_record(
        &mut self,
        record: ByteRecord,
        options: &QueryOptions,
    ) -> Result<(), CliError> {
        let record = StringRecord::try_from(record)?;

        if let Some(ref matcher) = self.scope
            && !matcher.is_match(&record, options.match_options())
        {
            return Ok(());
        }

        let s = self.uri.get(&record, options)?;
        let p = self.rdf_ns.get("type")?;
        let o = self.skos_ns.get("Concept")?;

        match self.graph.insert(&s, p, o) {
            Err(e) => return Err(CliError::AdHoc(e.to_string())),
            Ok(false) => {
                // We expect that each record is a new concept. A value
                // of `false` means that the graph insertion doesn't
                // changed the underlying graph. This happens when the
                // triple is already present.
                return Err(CliError::AdHoc(format!(
                    "the skos graph already contains a concept with iri {:?}.",
                    s
                )));
            }
            _ => (),
        }

        for concept in self.groups.values() {
            for (p, o) in
                concept.labels(&record, options, &self.translit)?
            {
                self.graph.insert(&s, p, o).unwrap();
            }
        }

        for collection in self.collections.values_mut() {
            collection.process_record(&record, options, &s)?;
        }

        Ok(())
    }

    pub(crate) fn finish(&mut self) -> Result<(), CliError> {
        // finish collections
        for collection in self.collections.values() {
            collection.finish(&mut self.graph)?;
        }

        Ok(())
    }

    pub(crate) fn serialize_graph(
        mut self,
        writer: &mut Writer,
        format: &Format,
        normalize: bool,
    ) -> Result<(), CliError> {
        self.finish()?;

        if normalize && *format != Format::Nq {
            return Err(CliError::Rdf(
                "Graph normalization requires N-Quads format".into(),
            ));
        }

        match format {
            Format::Turtle => {
                let config =
                    TurtleConfig::default().with_pretty(self.pretty);
                let mut ser =
                    TurtleSerializer::new_with_config(writer, config);
                ser.serialize_graph(&self.graph)
                    .map_err(|err| CliError::Rdf(err.to_string()))?;
            }
            Format::Nt => {
                let config = NTriplesConfig::default();
                let mut ser =
                    NTriplesSerializer::new_with_config(writer, config);
                ser.serialize_graph(&self.graph)
                    .map_err(|err| CliError::Rdf(err.to_string()))?;
            }
            Format::Nq => {
                let dataset = graph_to_dataset(&self.graph)?;

                if normalize {
                    c14n::sophia::normalize(&dataset, writer)
                        .map_err(|e| CliError::Rdf(e.to_string()))?;
                } else {
                    let config = NQuadsConfig::default();
                    let mut ser = NQuadsSerializer::new_with_config(
                        writer, config,
                    );
                    ser.serialize_dataset(&dataset).map_err(|err| {
                        CliError::AdHoc(err.to_string())
                    })?;
                }
            }
        }

        Ok(())
    }
}
