# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.9.0] - 2026-12-14

A topology can now say which outside systems each stage uses, such as databases, files and AI models. Composites now have inputs and outputs in place of boundary ports, so code that builds a composite must change.

### Added
- A stage can list its ports, with the system behind each port and the address of that system.
- A topology now fails to build or load when a stage has ports that are not valid, such as two with the same name.

### Changed
- Composites have inputs and outputs in place of boundary ports.
- Several event types now show as { A | B } in place of { A, B }.
- Topologies with composites that 0.8 saved no longer load. Upgrade ObzenFlow and Studio together.

## [0.8.0] - 2026-11-07

Built-in middleware now describes its settings in the same way as custom middleware, so a new setting no longer needs a release of this crate. A stage that writes several event types can now name each one.

### Added
- Each middleware setting carries its value, where the value came from and the text to show for it.
- A middleware can carry a short summary, such as the threshold of a circuit breaker.
- Several event types show as a set of names, such as { OrderAccepted, OrderRejected }.

### Changed
- On load, a topology now checks only the form of each middleware setting. It accepts a value out of range or a missing setting.
- When a topology works out the event types of its edges, it keeps each type that you set.
- Topologies that 0.7 saved no longer load. Upgrade ObzenFlow and Studio together.

### Removed
- This release removes the separate types for the settings of the rate limiter, the circuit breaker and retry. Read these settings as you read the settings of any middleware.

## [0.7.0] - 2026-10-15

### Added
- Merge stages combine several streams of the same event type into one. Code that handles every kind of stage must now handle merge stages too.

## [0.6.0] - 2026-10-06

A stage now lists every middleware attached to it, so it can show two rate limiters, one for each effect.

### Added
- Each middleware setting says where its value came from, such as the code or a configuration file.

### Changed
- Each middleware attachment has a key, and no two attachments in a topology have the same key.
- A topology now fails to load when a middleware setting is malformed, such as a null value or a value with no source.
- A change to the details of a stage now fails when the new details are not valid, and the topology stays as it was.
- Topologies that 0.5 saved no longer load. Upgrade ObzenFlow and Studio together.

## [0.5.1] - 2026-07-11

Although this is a patch release, it breaks topologies that 0.5.0 saved with edges into or out of a composite. Upgrade ObzenFlow and Studio together, and build those topologies again.

### Changed
- An edge into or out of a composite now names the port that it uses. An edge between two composites names a port of each.
- Validation fails when that port is missing or does not match.

## [0.5.0] - 2026-07-09

A topology can now describe a composite, such as a saga or a map-reduce job, as one named unit.

### Added
- The ports of a composite show where it connects to the rest of the flow, through which member stages and with which event types.
- Each member of a composite can state its part, such as the compensation stage of a saga.
- The description of a composite carries a version number, and descriptions that 0.4 saved still load.

### Changed
- An edge inside a composite now names its lane, such as data or status.
- Code must now build the description of a composite with its constructors.

## 0.4.0 - 2026-05-10

ObzenFlow and Studio now share one topology format. ObzenFlow serves the topology of a flow in it, and Studio reads it.

### Added
- You can save a whole topology as JSON and load it back.
- Stages and edges carry typed details, such as the status and middleware of each stage and the event types on each edge.
- Helpers work out the role of each stage, whether it sits in a feedback loop, and the event type of each edge.
- You can change the details of a stage after you build the topology.
- Event types show without their module path.

### Changed
- The crate now writes stage types, roles and edge kinds in JSON in lowercase with underscores, such as finite_source. Rewrite JSON that 0.3 saved to match.
- A flow name that you set now wins over a name taken from the source stages.
- Two edges are equal when they join the same stages in the same direction, whatever else they carry.
- Code must now build stages and edges with their constructors, and clone an edge where it copied one before.

### Removed
- This release removes the free-form extension fields and the separate type for stage metadata. Use the typed details of stages and edges in their place.

## [0.3.1] - 2026-03-01

This release changes no code. It updates the contributing guide, the trademark notice and the licence years, and contributors now sign off each commit under the Developer Certificate of Origin.

## 0.3.0 - 2026-02-20

### Added
- A topology can tell which feedback loop a stage belongs to, and list the stages in that loop. A loop keeps its id when you build the same topology again.

## 0.2.0 - 2026-01-18

This is the first release on crates.io. Validation now checks that each connection makes sense for the stages that it joins.

### Added
- Stage roles and edge kinds tell sources, processing stages and sinks apart, and mark edges that feed back upstream.
- You can build a draft topology with only basic checks, and validate it fully later.
- A topology can list its sources and its sinks.
- Validation errors say which connection is wrong, which source or sink is missing, and which stages cannot reach a sink.

### Changed
- A new stage now needs its type, and a new edge needs its kind.
- Validation also checks each connection against the types of its stages, and that every stage sits on a path from a source to a sink.

## 0.1.0 - 2025-08-14

The first version, extracted from ObzenFlow. It describes a flow's stages and how they connect, for both ObzenFlow and Studio, and it builds for WebAssembly.

### Added
- Stage and edge types, stage ids, and a builder for putting a topology together.
- Checks that every stage is connected, and cycle detection that allows feedback loops through several stages but refuses a stage connected to itself.

[Unreleased]: https://github.com/ObzenFlow/obzenflow-topology/compare/v0.9.0...HEAD
[0.9.0]: https://github.com/ObzenFlow/obzenflow-topology/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/ObzenFlow/obzenflow-topology/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/ObzenFlow/obzenflow-topology/releases/tag/v0.7.0
[0.6.0]: https://github.com/ObzenFlow/obzenflow-topology/releases/tag/v0.6.0
[0.5.1]: https://github.com/ObzenFlow/obzenflow-topology/releases/tag/v0.5.1
[0.5.0]: https://github.com/ObzenFlow/obzenflow-topology/releases/tag/v0.5.0
[0.3.1]: https://github.com/ObzenFlow/obzenflow-topology/releases/tag/v0.3.1
