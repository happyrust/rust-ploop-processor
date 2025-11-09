use ploop_rs::{PloopProcessor, Vertex};
use serde::Deserialize;

#[derive(Deserialize)]
struct ExpectedSpan {
    bulge: f64,
    point: ExpectedPoint,
}

#[derive(Deserialize)]
struct ExpectedPoint {
    x: f32,
    y: f32,
}

#[derive(Deserialize)]
struct ExpectedProfile {
    start_point: ExpectedPoint,
    spans: Vec<ExpectedSpan>,
    close: ExpectedSpan,
}

fn build_ploo1_vertices() -> Vec<Vertex> {
    vec![
        Vertex::with_fradius(0.0, 0.05, 0.0, None),
        Vertex::with_fradius(-1604.77, -0.65, 0.0, Some(2778.67)),
        Vertex::with_fradius(-3210.0, 2778.67, 0.0, Some(2778.67)),
        Vertex::with_fradius(-1604.77, 5558.05, 0.0, Some(2778.67)),
        Vertex::with_fradius(0.0, 5557.34, 0.0, None),
        Vertex::with_fradius(0.0, 0.05, 0.0, None),
    ]
}

#[test]
fn gm_spans_align_with_expected_asset() {
    let expected: ExpectedProfile =
        serde_json::from_reader(std::fs::File::open("../test-data/gm_spans/ploo-1_expected.json").unwrap())
            .unwrap();

    let vertices = build_ploo1_vertices();
    let processor = PloopProcessor::new(0.01, false);
    let result = processor.process(vertices);

    assert!(
        (result.processed_vertices[0].x - expected.start_point.x).abs() < 0.1
            && (result.processed_vertices[0].y - expected.start_point.y).abs() < 0.1
    );

    assert_eq!(result.bulges.len(), result.processed_vertices.len());
    assert_eq!(
        expected.spans.len(),
        result.processed_vertices.len().saturating_sub(2)
    );

    for (i, exp) in expected.spans.iter().enumerate() {
        let idx = i + 1;
        let point = &result.processed_vertices[idx];
        let bulge = result.bulges[idx];
        assert!((bulge - exp.bulge).abs() < 5e-4);
        assert!((point.x - exp.point.x).abs() < 0.2);
        assert!((point.y - exp.point.y).abs() < 0.2);
    }

    let close_point = &result.processed_vertices[0];
    let close_bulge = result.bulges[0];
    assert!((close_bulge - expected.close.bulge).abs() < 1e-6);
    assert!((close_point.x - expected.close.point.x).abs() < 0.1);
    assert!((close_point.y - expected.close.point.y).abs() < 0.1);
}
