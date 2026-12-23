//! Files written by the published version 1.1.1 must stay readable. The
//! sessions were saved from scans of an image that `testimg` builds the same
//! way every time, so the files they list can be recovered and compared.

use rescueforge::control::{Control, Progress};
use rescueforge::model::SourceSpec;
use rescueforge::recover::{recover, Outcome, RecoverOptions};
use rescueforge::scan;
use rescueforge::session::Session;
use rescueforge::settings::Settings;
use rescueforge::source::Source;
use rescueforge::testimg::{self, sample_tree, Reuse};
use std::path::Path;

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new("tests/fixtures/v1.1.1").join(name)
}

#[test]
fn sessions_of_1_1_1_open_and_recover_the_same_files() {
    let tree = sample_tree();
    let src = Source::from_bytes(testimg::ntfs::build(&tree, 24 << 20));
    for name in ["quick", "stopped"] {
        let s = Session::load(&fixture(&format!("{name}.rfsession"))).unwrap();
        assert_eq!(s.created, 1_766_000_000);
        assert_eq!(s.source_len, src.len());
        assert_eq!(
            s.source,
            SourceSpec::Image {
                path: "E:\\images\\card.img".into()
            }
        );
        assert_eq!(s.finished, name == "quick");
        assert_eq!(s.files.len(), 11);

        let out = std::env::temp_dir().join(format!("rescueforge-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(&out).unwrap();
        let report = recover(
            &src,
            &s.files,
            &out,
            RecoverOptions::default(),
            &Control::new(),
            &Progress::new(),
        );
        assert_eq!(report.ok, 11, "{:?}", report.problems);
        assert!(report.problems.iter().all(|p| p.outcome == Outcome::Ok));
        let mut same = 0;
        for f in tree.files.iter().filter(|f| tree.is_deleted(f)) {
            let got = std::fs::read(out.join(f.path.replace('/', "\\"))).unwrap();
            assert_eq!(got.len(), f.data.len());
            if f.reuse == Reuse::None {
                assert!(got == f.data, "{}", f.path);
                same += 1;
            }
        }
        assert!(same >= 8);
        std::fs::remove_dir_all(&out).unwrap();

        // The stopped one can be continued.
        assert_eq!(s.resume.is_some(), name == "stopped");
        if let Some(point) = s.resume {
            let options = scan::ScanOptions {
                resume: Some(point),
                ..s.options
            };
            let (_, log) = scan::run_collect(&src, &options);
            assert!(
                log[0].starts_with("Continuing the deep scan at 12.0 MB"),
                "{log:?}"
            );
        }
    }
}

#[test]
fn settings_of_1_1_1_are_kept() {
    let dir = std::env::temp_dir().join(format!("rescueforge-set-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(fixture("settings.json"), dir.join("settings.json")).unwrap();
    let s = Settings::load(&dir);
    assert!(s.deep_default);
    assert_eq!(s.recent_images, vec!["E:\\images\\card.img".to_string()]);
    assert!(!dir.join("settings.json.damaged").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}
