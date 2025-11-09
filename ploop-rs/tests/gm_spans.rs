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

fn load_vertices_from_report(path: &str) -> Vec<Vertex> {
    #[derive(Deserialize)]
    struct Report {
        original_vertices: Vec<Vertex>,
    }

    let file = std::fs::File::open(path).expect("无法打开report文件");
    let report: Report = serde_json::from_reader(file).expect("无法解析report JSON");
    report.original_vertices
}

#[test]
fn gm_spans_align_with_expected_asset() {
    let cases = vec![
        (
            "ploo-1",
            build_ploo1_vertices(),
            "../test-data/gm_spans/ploo-1_expected.json",
        ),
        (
            "1KA-ARCH-P-R-K701",
            load_vertices_from_report(
                "../test-data/rust_results/1KA-ARCH-P-R-K701_ploop_1_report.json",
            ),
            "../test-data/gm_spans/1KA-ARCH-P-R-K701_expected.json",
        ),
    ];

    for (name, vertices, expected_path) in cases {
        let expected: ExpectedProfile =
            serde_json::from_reader(std::fs::File::open(expected_path).unwrap()).unwrap();

        let processor = PloopProcessor::new(0.01, false);
        let result = processor.process(vertices);

        assert!(
            (result.processed_vertices[0].x - expected.start_point.x).abs() < 0.2
                && (result.processed_vertices[0].y - expected.start_point.y).abs() < 0.2,
            "case {} start point mismatch",
            name
        );

        assert_eq!(result.bulges.len(), result.processed_vertices.len());
        assert!(
            result.processed_vertices.len() >= expected.spans.len() + 1,
            "case {} span count insufficient",
            name
        );

        for (i, exp) in expected.spans.iter().enumerate() {
            let idx = i + 1;
            let point = &result.processed_vertices[idx];
            let bulge = result.bulges[idx];
            assert!(
                (bulge - exp.bulge).abs() < 1e-3,
                "case {} bulge mismatch at span {}",
                name,
                i
            );
            assert!(
                (point.x - exp.point.x).abs() < 0.2 && (point.y - exp.point.y).abs() < 0.2,
                "case {} point mismatch at span {}",
                name,
                i
            );
        }

        let close_point = &result.processed_vertices[0];
        let close_bulge = result.bulges[0];
        assert!(
            (close_bulge - expected.close.bulge).abs() < 1e-3,
            "case {} close bulge mismatch",
            name
        );
        assert!(
            (close_point.x - expected.close.point.x).abs() < 0.2
                && (close_point.y - expected.close.point.y).abs() < 0.2,
            "case {} close point mismatch",
            name
        );
    }
}
