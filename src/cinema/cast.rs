use super::sets::{Item, Scene};
use super::*;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Actor {
    Car,
    Home,
    Ren,
    Ghost,
    Paper,
    Waiver,
    Ada,
    Beast,
    Touch,
    Dial,
    Mask,
    Cove,
}
use Actor::*;

impl Actor {
    pub fn visible(self, n: usize, t: f32) -> bool {
        match self {
            Home => n == 6,
            Ren => !matches!(n, 6) && !(n == 4 && t >= 12.84),
            Ghost => n == 1 && (11.02..14.44).contains(&t),
            Paper => n != 3,
            Waiver => n == 3,
            Ada => !(n == 1 && t > 24.96 || n == 3 && (12.32..19.).contains(&t)),
            Beast => n == 1 && t >= 24.96,
            Mask => n == 3 && (11.65..19.).contains(&t),
            Touch => n == 5 && t > 11.02 || n == 6 && t < 2.9,
            _ => true,
        }
    }
}

#[derive(Component)]
pub(super) struct Bind(Transform);
struct Player {
    n: usize,
    t: f32,
    tap: f32,
    ren: f32,
    ada: f32,
}
fn posed(m: &mut Transform, pivot: Vec3, rot: Quat) {
    m.translation = pivot + rot * (m.translation - pivot);
    m.rotation = rot * m.rotation;
}
fn directed(name: &str, tr: &mut Transform, show: &mut Visibility, player: &Player, role: Actor) {
    let Player {
        t,
        n,
        tap,
        ren,
        ada,
    } = *player;
    let blink = [
        1.67, 3.38, 6.73, 9.58, 11.7, 14.31, 17.2, 21.78, 24.62, 27.48, 31.,
    ]
    .iter()
    .map(|a| pulse(t, *a, 0.071))
    .sum::<f32>()
    .min(1.);
    let breath = (t * 2.46).sin();
    if role == Ren {
        if !matches!(
            name,
            "RenHead"
                | "RenBody"
                | "RenArmL"
                | "RenArmR"
                | "RenForearmL"
                | "RenForearmR"
                | "RenHandL"
                | "RenHandR"
                | "RenMouth"
                | "RenEyeL"
                | "RenEyeR"
                | "RenLidL"
                | "RenLidR"
                | "RenHair"
                | "RenBrowL"
                | "RenBrowR"
        ) {
            return;
        }
        let glance = match n {
            1 => ease(5.8, 7.72, t) * 0.22 - 0.64 * ease(8.68, 10.5, t) + 0.67 * ease(15., 18., t),
            2 => -0.32 + 0.58 * ease(6.1, 7.5, t) - 0.16 * ease(17.8, 20.4, t),
            3 => -0.44 + 0.64 * ease(2.83, 5.25, t) + 0.08 * (t * 2.1).sin(),
            4 => 0.24 - 0.55 * ease(2.1, 4.23, t),
            _ => -0.14 + 0.29 * ease(0.4, 3.65, t),
        };
        let remorse = match n {
            2 => ease(18., 21.25, t),
            3 => 1. - ease(3.1, 5.99, t) + 0.67 * ease(19., 22.9, t),
            5 => 1. - ease(0.7, 4.5, t),
            _ => 0.18,
        };
        let tilt = 0.112 * remorse + 0.036 * breath + 0.016 + 0.022 * ren;
        let head = Quat::from_euler(
            EulerRot::YXZ,
            glance,
            tilt,
            0.026 * breath + 0.048 * remorse,
        );
        let neck = vec3(0., 1.55, 0.01);
        let sway = Quat::from_euler(
            EulerRot::YXZ,
            glance * 0.18,
            0.028 * breath + remorse * 0.039,
            0.018 * (t * 2.17).cos(),
        );
        let side = if name.ends_with('L') { 1. } else { -1. };
        if name.starts_with("RenArm")
            || name.starts_with("RenForearm")
            || name.starts_with("RenHand")
        {
            let clench = if n == 3 || n == 5 {
                ease(0.15, 1.37, t) * (1. - ease(4., 5.74, t))
            } else {
                0.
            };
            let reach = if side > 0. { clench } else { 0. };
            if !name.starts_with("RenArm") {
                posed(
                    tr,
                    vec3(side * 0.261, 1.153, 0.02),
                    Quat::from_euler(
                        EulerRot::XYZ,
                        -0.21 * remorse - 1.34 * reach,
                        0.12 * breath,
                        -0.58 * side * reach,
                    ),
                );
            }
            posed(
                tr,
                vec3(0.202 * side, 1.459, 0.),
                Quat::from_euler(
                    EulerRot::XYZ,
                    0.027 * breath - 0.46 * reach,
                    0.11 * side,
                    side * (0.05 + 0.21 * reach),
                ),
            );
        } else if name != "RenBody" {
            if name.starts_with("RenEye") {
                tr.scale.y *= 1. - blink * 0.975;
                tr.translation.y -= 0.003 * blink;
            }
            if name.starts_with("RenLid") {
                tr.scale.y *= 1. - blink * 0.8;
                tr.translation.y -= 0.004 * blink;
            }
            if name.starts_with("RenBrow") {
                tr.translation.y += 0.006 * remorse + 0.0026 * ren;
                tr.rotate_local_z(-0.10 * side * remorse);
            }
            if name == "RenMouth" {
                tr.scale.y *= 0.68 + 0.91 * ren;
                tr.translation.y -= 0.0035 * ren;
            }
            if name == "RenHair" {
                tr.rotate_local_z(0.012 * (t * 3.9).sin());
            }
            posed(tr, neck, head);
        }
        posed(tr, vec3(0., 1., 0.), sway);
        return;
    }
    match name {
        "TrainDoorL" | "TrainDoorR" => {
            let amount = if n == 1 {
                ease(30.6, 32.17, t)
            } else if n == 6 {
                ease(8.99, 10.41, t)
            } else {
                0.
            };
            tr.translation.x += if name.ends_with('L') { -0.96 } else { 0.96 } * amount;
        }
        "TrainStrapsL" | "TrainStrapsR" => tr
            .rotate_local_x(0.073 * (t * 2.35 + if name.ends_with('L') { 0. } else { 0.42 }).sin()),
        "AdaLids" | "AdaHead" | "AdaTear" | "AdaMouth" | "AdaBrowL" | "AdaBrowR" => {
            let turn = if n == 6 {
                ease(0.65, 2.8, t)
            } else {
                0.33 * (t * 1.2).sin()
            };
            let face = Quat::from_euler(
                EulerRot::YXZ,
                -0.15 * turn,
                0.037 * breath - 0.024 * ada,
                0.015 * (t * 1.3).cos() + 0.048 * turn,
            );
            if name == "AdaMouth" {
                tr.scale.y *= 0.65 + 0.86 * ada;
                tr.translation.y -= 0.0035 * ada;
            }
            if name.starts_with("AdaBrow") {
                tr.translation.y += 0.004 * ada - 0.003 * blink;
            }
            posed(tr, vec3(-0.07, 1.869, 0.304), face);
            if name == "AdaLids" {
                *show = if blink > 0.21 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            if name == "AdaTear" {
                tr.translation.y -= 0.041 * ease(5.1, 10.3, t);
            }
        }
        "AdaHand" => tr.rotate_local_x(-0.185 + 0.183 * tap + 0.011 * breath),
        "Drift" => tr.translation.y += 0.08 * (t * 0.94).cos(),
        "Scanner" | "Quartz" | "ScanBand" if role == Ada && n == 6 => {
            tr.translation.z -= 1.3 * ease(0.72, 1.64, t);
            tr.translation.y += 4. * ease(1.55, 2.8, t);
            if t > 2.4 || name == "ScanBand" {
                *show = Visibility::Hidden;
            }
        }
        "ScanBand" => {
            tr.translation.y = 1.1 + 0.39 * (t * 2.).sin();
        }
        "EchoHead" => tr.rotate_local_y(0.17 * breath),
        "EchoHalo" => tr.rotate_local_z(0.47 * t),
        "IceJaw" => tr.rotate_local_x(0.17 + 0.47 * pulse(t, 27., 0.52)),
        "IceHead" => tr.rotate_local_z(0.21 * ease(25.22, 27.1, t)),
        "CarapaceRotor" => tr.rotate_local_z(t * 0.78),
        "ClockDrive" => tr.rotate_local_z(-0.11 * t),
        "ClockOrbit" => tr.rotate_local_z(0.146 * t),
        "ClockEscapement" => tr.rotate_local_z(-0.032 * (TAU * t * 1.6).sin()),
        "ClockCrown" => tr.rotate_local_z(0.02 * t),
        "ClockMinute" | "ClockHour" => {
            let tick = if n == 6 {
                ease(6.07, 6.26, t) + 0.071 * pulse(t, 6.27, 0.054)
            } else {
                0.
            };
            tr.rotate_local_z(-PI * tick / if name == "ClockMinute" { 30. } else { 360. });
        }
        "ClockTetherL" | "ClockTetherR" => {
            let at = if name.ends_with('L') { 3.1 } else { 3.75 };
            if n == 6 {
                let k = ease(at, at + 0.62, t);
                tr.scale *= 1. - k * 0.999;
                tr.rotate_local_z(k * if name.ends_with('L') { 0.57 } else { -0.57 });
                if k > 0.999 {
                    *show = Visibility::Hidden;
                }
            }
        }
        _ if name.starts_with("ClockPinion") => {
            tr.rotate_local_z(if name.ends_with('0') || name.ends_with('2') {
                t * 0.61
            } else {
                -t * 0.61
            })
        }
        "GodHalo" => tr.rotate_local_z(0.18 * t),
        "GodJaw" => tr.rotate_local_x(0.095 + 0.43 * pulse(t, 16.86, 0.48) + ada * 0.28),
        "Beacon" => tr.rotate_local_y(t * 0.72),
        _ => {}
    }
}

type Joint<'a> = (
    &'a Name,
    &'a mut Transform,
    &'a mut Visibility,
    Option<&'a Bind>,
);
pub(super) fn act(
    mut c: Commands,
    s: Res<Session>,
    g: Res<Game>,
    mut set: Query<(Entity, &Scene, &mut Transform)>,
    children: Query<&Children>,
    mut joints: Query<Joint, (Without<Scene>, Without<Mesh3d>)>,
) {
    let Some(n) = current(&s, &g) else { return };
    let t = s.since;
    let room = shots::sample(n, &g, t).room;
    let rhythm = match n {
        2 => [16.45, 16.91, 17.38],
        5 => [9.30, 9.8, 10.32],
        _ => [-1.; 3],
    };
    let tap = rhythm.iter().map(|&at| pulse(t, at, 0.082)).sum::<f32>();
    let player = Player {
        n,
        t,
        tap,
        ren: voice(n, t, true),
        ada: voice(n, t, false),
    };
    for (root, Scene(place, kind), mut pose) in &mut set {
        if room != *place {
            continue;
        }
        let Item::Person(role) = *kind else {
            continue;
        };
        if !role.visible(n, t) {
            continue;
        }
        match role {
            Mask => {
                let k = ease(11.67, 13.25, t);
                pose.scale = Vec3::splat(0.08 + 1.02 * k);
                pose.rotation = Quat::from_rotation_z((t * 1.47).cos() * 0.043);
            }
            Touch => {
                let b = if n == 5 {
                    ease(11.5, 13.74, t)
                } else {
                    1. - ease(0.72, 2.36, t)
                };
                let knock = if n == 5 && s.arc.taps > 0 {
                    pulse(t, s.arc.last_tap, 0.075)
                } else {
                    0.
                };
                pose.translation =
                    room.origin() + vec3(0.246, 1.748, 0.706) + vec3(0.4, -0.49, 0.26) * (1. - b)
                        - Vec3::Z * 0.042 * knock;
                pose.rotation = Quat::from_euler(EulerRot::YXZ, 0.35, -0.065 - 0.09 * knock, 0.118);
            }
            Ghost => pose.translation.y = room.origin().y + 0.13 + 0.042 * (t * 2.3).sin(),
            _ => {}
        }
        for id in children.iter_descendants(root) {
            let Ok((name, mut tr, mut show, bind)) = joints.get_mut(id) else {
                continue;
            };
            if let Some(rest) = bind {
                *tr = rest.0;
            } else {
                c.entity(id).insert(Bind(*tr));
            }
            *show = Visibility::Inherited;
            directed(name.as_str(), &mut tr, &mut show, &player, role);
        }
    }
}
