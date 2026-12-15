# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.9.0] - 2026-12-14

A stage can now list its ports and the system that each port connects to, such as a database, a file or an AI model. Composites now have inputs and outputs in place of boundary ports, so code that builds a composite must change.

### Added
- Each port can have the address of its system, such as the path of a file or a database table.
- You now get an error when you build or load a topology whose ports are not valid, such as two ports with the same name.

### Changed
- Composites have inputs and outputs in place of boundary ports.
- The display name of a set of event types is now { A | B } in place of { A, B }.
- This crate cannot load a topology with a composite from version 0.8. Upgrade ObzenFlow and Studio together.

## [0.8.0] - 2026-11-07

Built-in middleware now uses the same settings format as custom middleware, so you can add a setting without a release of this crate. A stage that writes several event types now has the name of each one.

### Added
- Each middleware setting has its value, the origin of the value and its display text.
- A middleware can have a short summary, such as the threshold of a circuit breaker.
- The display name of several event types is a set of names, such as { OrderAccepted, OrderRejected }.

### Changed
- When this crate loads a topology, it now checks only the form of each middleware setting. It accepts a value out of range or a missing setting.
- When this crate derives the event types of the edges, it keeps each type that you set.
- This crate cannot load a topology from version 0.7. Upgrade ObzenFlow and Studio together.

### Removed
- This crate no longer has separate types for the settings of the rate limiter, the circuit breaker and retry. Read these settings as you read the settings of any middleware.

## [0.7.0] - 2026-10-15

### Added
- Merge stages combine several streams of the same event type into one. Code that handles every kind of stage must now handle merge stages too.

## [0.6.0] - 2026-10-06

A stage can now have more than one middleware of the same kind, such as one rate limiter for each effect.

### Added
- Each middleware setting has the origin of its value, such as the code or a configuration file.

### Changed
- Each middleware attachment has a key, and no two attachments in a topology have the same key.
- This crate cannot load a topology with a malformed middleware setting, such as a null value or a value with no origin.
- When the new details of a stage are not valid, the change fails and the topology does not change.
- This crate cannot load a topology from version 0.5. Upgrade ObzenFlow and Studio together.

## [0.5.1] - 2026-07-11

In this patch release, the crate cannot load a topology from version 0.5.0 with an edge into or out of a composite. Upgrade ObzenFlow and Studio together, and build those topologies again.

### Changed
- An edge into or out of a composite now has the name of a port of that composite. An edge between two composites has the name of a port of each composite.
- Validation fails when the port is missing or does not match the edge.

## [0.5.0] - 2026-07-09

A topology can now hold a composite, such as a saga or a map-reduce job, as one named unit.

### Added
- Each port of a composite has the member stage that connects to the rest of the flow, and the event types that cross the port.
- Each member of a composite can have a class, such as the compensation class in a saga.
- The description of a composite has a version number, and this crate still loads descriptions from version 0.4.

### Changed
- An edge inside a composite now has the name of its lane, such as data or status.
- Code must now build the description of a composite with its constructors.

## 0.4.0 - 2026-05-10

ObzenFlow and Studio now use one topology format. ObzenFlow serves the topology of a flow in this format, and Studio reads it.

### Added
- You can save a whole topology as JSON and load it back.
- Stages and edges have typed details, such as the status and middleware of each stage and the event types on each edge.
- Helper functions find the role of each stage, whether the stage is in a feedback loop, and the event type of each edge.
- You can change the details of a stage after you build the topology.
- The display name of an event type has no module path.

### Changed
- This crate now writes stage types, roles and edge kinds in JSON in lowercase with underscores, such as finite_source. Rewrite JSON from version 0.3 to match.
- When you set a flow name, this crate now uses it in place of a name from the source stages.
- Two edges are equal when they connect the same stages in the same direction, whatever other data they have.
- Code must now build stages and edges with their constructors, and clone an edge where it copied one before.

### Removed
- This crate no longer has the free-form extension fields or the separate type for stage metadata. Use the typed details of stages and edges in their place.

## [0.3.1] - 2026-03-01

This release changes no code. It updates the contributing guide, the trademark notice and the licence years, and contributors now sign off each commit under the Developer Certificate of Origin.

## 0.3.0 - 2026-02-20

### Added
- You can now get the feedback loop of a stage and the list of stages in that loop. A loop has the same id when you build the same topology again.

## 0.2.0 - 2026-01-18

This is the first release on crates.io. Validation now checks each connection against the types of the stages that it connects.

### Added
- Each stage has a role, such as source or sink, and each edge has a kind, forward or backward.
- You can build a draft topology with only basic checks, and validate it fully later.
- You can get the sources and the sinks of a topology.
- Each validation error contains the wrong connection, the missing source or sink, or the stages that cannot reach a sink.

### Changed
- You must now give the type of each new stage and the kind of each new edge.
- Validation also checks each connection against the types of its stages, and that every stage is on a path from a source to a sink.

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
