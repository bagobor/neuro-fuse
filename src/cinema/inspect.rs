use super::*;

pub fn inspect(
    mut c: Commands,
    mut s: ResMut<Session>,
    mut g: ResMut<Game>,
    target: Res<Capture>,
    mut frame: Local<usize>,
    mut exit: MessageWriter<AppExit>,
) {
    const MOMENTS: [[f32; 14]; 6] = [
        [
            1., 3.1, 5.95, 7.26, 9.83, 11.93, 14.8, 17.2, 21.74, 23.02, 24.41, 27.56, 31.82, 34.21,
        ],
        [
            1.96, 4., 6.48, 7.99, 10.13, 12.61, 14.81, 16.63, 18.81, 21.33, 24.41, 25.88, 30.64,
            33.74,
        ],
        [
            1.87, 4.58, 6.34, 8.12, 9.95, 11.8, 13.46, 15.42, 16.94, 20.85, 24.62, 27.16, 30.76,
            34.28,
        ],
        [
            1., 2., 3., 4.25, 5.52, 6.5, 7.5, 8.65, 9.6, 10.73, 12.29, 13.87, 15.1, 16.87,
        ],
        [
            1., 3.06, 4.48, 5.7, 7.02, 8.52, 9.43, 9.98, 10.41, 11.6, 12.9, 13.92, 14.42, 14.85,
        ],
        [
            1.3, 2.5, 3.15, 4.45, 5.72, 6.55, 8.11, 10.46, 12.45, 15.77, 18.32, 19.39, 21.27, 25.38,
        ],
    ];
    let render = std::env::args()
        .find_map(|a| {
            a.strip_prefix("--reel=")
                .and_then(|x| x.parse::<usize>().ok())
        })
        .filter(|n| (1..=6).contains(n));
    let k = frame.saturating_sub(91);
    let (n, t, path, end) = if let Some(n) = render {
        let limit = (duration(n) * 24.) as usize;
        (
            n,
            k as f32 / 24.,
            (*frame >= 91 && k < limit).then(|| format!("take{k:04}.png")),
            k >= limit + 26,
        )
    } else {
        let j = k / 6;
        let n = (1 + j / 14).min(6);
        (
            n,
            MOMENTS[n - 1][j % 14],
            (*frame >= 91 && j < 84 && k % 6 == 5).then(|| format!("r{n}_{:02}.png", j % 14)),
            j > 87,
        )
    };
    if *frame == 0 || current(&s, &g) != Some(n) {
        let chapter = n.min(3);
        s.enter(&mut g, chapter);
        if n >= 4 {
            g.status = Status::Won;
            g.enemies.clear();
        }
        s.show(match n {
            5 => Screen::Reply,
            6 => Screen::Shore,
            _ => Screen::Film,
        });
        s.arc.taps = 0;
    }
    if n <= 3 && t >= 28. && !g.outside() {
        g.depart(None);
    }
    if n == 5 && t >= 14.3 {
        s.arc.taps = if t > 14.76 { 2 } else { 1 };
        s.arc.last_tap = if s.arc.taps == 2 { 14.8 } else { 14.34 };
    }
    s.since = t;
    g.events.clear();
    if let Some(path) = path {
        c.spawn(Screenshot::image(target.0.clone()))
            .observe(save_to_disk(path));
    }
    *frame += 1;
    if end {
        exit.write(AppExit::Success);
    }
}
