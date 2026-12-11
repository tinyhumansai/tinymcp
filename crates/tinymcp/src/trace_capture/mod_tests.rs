//! Unit tests for the capturing test subscriber.

use super::*;

#[test]
fn an_event_is_rendered_with_its_fields() {
    install();
    install();

    tracing::info!(marker = "trace-capture-probe", "probe message");

    assert!(
        captured()
            .iter()
            .any(|line| line.contains("trace-capture-probe") && line.contains("probe message"))
    );
}

#[test]
fn a_span_can_be_created_and_entered() {
    install();

    let span = tracing::info_span!("probe_span");
    let _entered = span.enter();
    tracing::debug!("inside a span");

    assert!(captured().iter().any(|line| line.contains("inside a span")));
}
