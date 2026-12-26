use flux_ast::*;

fn bound(signal: SignalRef) -> ConstraintNode {
    ConstraintNode::Bound(BoundNode {
        signal,
        lower: Value::Integer(0),
        upper: Value::Integer(1),
        severity: Severity::Hard,
    })
}

fn wrapped() -> [ConstraintNode; 2] {
    let inner = ConstraintNode::And(vec![
        bound(SignalRef::local("a")),
        bound(SignalRef::local("b")),
    ]);
    [
        ConstraintNode::Delegate(DelegateNode {
            source_agent: "a".into(),
            target_agent: "b".into(),
            constraint: Box::new(inner.clone()),
            protocol: DelegateProtocol::Sync,
        }),
        ConstraintNode::CoIterate(CoIterateNode {
            agents: vec![],
            constraints: vec![inner],
            convergence: ConvergenceCriteria::MaxIterations(1),
            conflict_resolution: ResolutionPolicy::Priority,
        }),
    ]
}

#[test]
fn severity_looks_inside_delegation() {
    for n in wrapped() {
        assert_eq!(n.max_severity(), Severity::Hard);
    }
}

#[test]
fn leaves_are_counted_inside_delegation() {
    for n in wrapped() {
        assert_eq!(n.leaf_count(), 2);
    }
}

#[test]
fn a_remote_signal_is_distributed() {
    assert!(bound(SignalRef::remote("x", "other")).is_distributed());
}

#[test]
fn a_rate_of_change_is_temporal() {
    let d = ConstraintNode::Delta(DeltaNode {
        signal: SignalRef::local("x"),
        max_delta: Value::Integer(1),
        window: Window::PerFrame,
        severity: Severity::Soft,
    });
    assert!(d.has_temporal());
}

#[test]
fn a_very_deep_tree_can_be_queried() {
    let mut n = bound(SignalRef::local("x"));
    for _ in 0..1_000_000 {
        n = ConstraintNode::Not(Box::new(n));
    }
    assert_eq!(n.leaf_count(), 1);
    assert_eq!(n.max_severity(), Severity::Hard);
    assert!(!n.is_distributed() && !n.has_temporal());
    // Dropping the tree recurses, so leave it to the process exit.
    std::mem::forget(n);
}
