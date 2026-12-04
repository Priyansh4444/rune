use rune::{Cx, El, Env, Runtime, col};
use rune_kit::{Kit, Skeleton};

// The root always fills the window, so the 200-point parent sits inside it.
fn view(k: &Kit, _: &mut Cx<Kit>) -> El {
    col().child(
        col()
            .w(200.0)
            .gap(8.0)
            .child(Skeleton::new().build(k).key("block"))
            .child(Skeleton::new().lines(3).height(12.0).build(k).key("para"))
            .child(Skeleton::new().circle(36.0).build(k).key("avatar"))
            .child(Skeleton::new().size(120.0, 20.0).lines(2).build(k).key("fixed")),
    )
}

fn runtime() -> Runtime<Kit> {
    let k = Kit::neutral(true);
    let mut rt = Runtime::new(k, view, (240.0, 400.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt
}

fn size(rt: &Runtime<Kit>, key: &str) -> [f32; 2] {
    let (r, _) = rt.presented(key).unwrap_or_else(|| panic!("no {key}"));
    [r[2], r[3]]
}

#[test]
fn skeleton_fills_width_by_default_and_takes_explicit_sizes() {
    let rt = runtime();
    assert_eq!(size(&rt, "block"), [200.0, 16.0]);
    assert_eq!(size(&rt, "avatar"), [36.0, 36.0]);
}

#[test]
fn skeleton_lines_stack_with_a_shorter_last_line() {
    let rt = runtime();
    // Three 12-point bars 8 points apart.
    assert_eq!(size(&rt, "para"), [200.0, 52.0]);
    let bars: Vec<[f32; 4]> = rt
        .elements()
        .into_iter()
        .filter(|e| e.path.contains("para") && e.key.as_deref().is_some_and(|k| k.starts_with("bar")))
        .map(|e| e.rect)
        .collect();
    assert_eq!(bars.len(), 3, "{bars:?}");
    assert_eq!(bars.iter().map(|r| r[2]).collect::<Vec<_>>(), vec![200.0, 200.0, 120.0]);
    assert!(bars.iter().all(|r| r[3] == 12.0), "{bars:?}");
    // A fixed width shortens the last line against that width, not the parent's.
    assert_eq!(size(&rt, "fixed")[0], 120.0);
    let fixed: Vec<f32> = rt
        .elements()
        .into_iter()
        .filter(|e| e.path.contains("fixed") && e.key.as_deref().is_some_and(|k| k.starts_with("bar")))
        .map(|e| e.rect[2])
        .collect();
    assert_eq!(fixed, vec![120.0, 72.0]);
}

#[test]
fn skeleton_pulses_on_the_wall_clock() {
    let mut rt = runtime();
    let at = |rt: &Runtime<Kit>| rt.presented("block").map(|(_, o)| o).unwrap();
    let start = at(&rt);
    rt.frame(1.0);
    let half = at(&rt);
    assert!(half < start - 0.2, "pulse dims mid-period: {start} -> {half}");
}
