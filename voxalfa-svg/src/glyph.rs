pub const SEGNO_WIDTH: f32 = 2.0;
pub const SEGNO_HEIGHT: f32 = 3.0;

pub const FERMATA_WIDTH_SCALE: f32 = 1.5;
pub const STACCATO_WIDTH_SCALE: f32 = 0.30;
pub const MARCATO_WIDTH_SCALE: f32 = 0.85;
pub const TOUCH_SIZE_RATIO: f32 = 0.6;

const FERMATA_WIDTH: f32 = 56.0;
const FERMATA_HEIGHT: f32 = 31.0;

const STACCATO_SIZE: f32 = 4.0;

const MARCATO_WIDTH: f32 = 1.0;
const MARCATO_HEIGHT: f32 = 1.1;

/// https://commons.wikimedia.org/wiki/File:SegnoTeken.svg
pub fn segno(left: f32, top: f32, width: f32) -> String {
    let height = width * SEGNO_HEIGHT / SEGNO_WIDTH;
    let scale_x = width / SEGNO_WIDTH;
    let scale_y = height / SEGNO_HEIGHT;

    format!(
        r##"<g
  class="marker marker-segno"
  transform="translate({left:.2} {top:.2}) scale({scale_x:.4} {scale_y:.4})"
>
  <path
    transform="matrix(0.004,0,0,-0.004,1,1.5)"
    d="m -202,-50 c 0,17 13,30 30,30 17,0 30,-13 30,-30 0,-17 -13,-30 -30,-30 -17,0 -30,13 -30,30 z M 142,50 c 0,17 13,30 30,30 17,0 30,-13 30,-30 0,-17 -13,-30 -30,-30 -17,0 -30,13 -30,30 z M -35,-227 c 0,34 17,59 54,59 39,0 58,-31 58,-62 0,-27 -15,-55 -40,-64 8,-29 36,-51 69,-51 38,0 66,35 66,75 0,99 -83,168 -172,219 l -190,-324 -60,0 204,349 c -104,58 -204,132 -204,245 0,86 62,156 144,156 79,0 141,-68 141,-148 0,-34 -17,-59 -54,-59 -39,0 -58,31 -58,62 0,27 15,55 40,64 -8,29 -36,51 -69,51 -38,0 -66,-35 -66,-75 0,-99 83,-168 172,-219 l 190,324 60,0 L 46,26 c 104,-58 204,-132 204,-245 0,-86 -62,-156 -144,-156 -79,0 -141,68 -141,148 z"
    fill="#000000"
  />
</g>"##
    )
}

/// https://commons.wikimedia.org/wiki/File:Fermata.svg
pub fn fermata(x: f32, bottom: f32, width: f32) -> String {
    let height = width * FERMATA_HEIGHT / FERMATA_WIDTH;
    let scale_x = width / FERMATA_WIDTH;
    let scale_y = height / FERMATA_HEIGHT;
    let left = x - width / 2.0;
    let top = bottom - height;

    format!(
        r##"<g
  class="touch-fermata"
  transform="translate({left:.2} {top:.2}) scale({scale_x:.4} {scale_y:.4})"
>
  <g transform="matrix(0.117858,0,0,0.117873,-1.4645,-24.78159)">
    <path
      transform="matrix(2.375,0,0,1.9,-391.25,-445.376)"
      d="M 290,457.36218 C 290,471.1693 281.04569,482.36218 270,482.36218 C 258.95431,482.36218 250,471.1693 250,457.36218 C 250,443.55506 258.95431,432.36218 270,432.36218 C 281.04569,432.36218 290,443.55506 290,457.36218 L 290,457.36218 z "
      fill="#000000"
    />
    <path
      d="M 15,467.36218 C 35,332.36218 130,212.36218 250,212.36218 C 370,212.36218 465,332.36218 485,467.36218 C 486,472.36218 461,472.36218 460,467.36218 C 435,372.36218 370,282.36218 250,282.36218 C 130,282.36218 65,372.36218 40,467.36218 C 39,472.36218 14,472.36218 15,467.36218 z "
      fill="#000000"
    />
  </g>
</g>"##
    )
}

pub fn staccato(x: f32, bottom: f32, width: f32) -> String {
    let height = width;
    let scale_x = width / STACCATO_SIZE;
    let scale_y = height / STACCATO_SIZE;
    let left = x - width / 2.0;
    let top = bottom - height;

    format!(
        r#"<g
  class="touch-fill touch-staccato"
  transform="translate({left:.2} {top:.2}) scale({scale_x:.4} {scale_y:.4})"
>
  <path d="M2 0 a2 2 0 1 0 0.001 0 Z" />
</g>"#
    )
}

pub fn marcato(x: f32, bottom: f32, width: f32) -> String {
    let height = width * MARCATO_HEIGHT / MARCATO_WIDTH;
    let scale_x = width / MARCATO_WIDTH;
    let scale_y = height / MARCATO_HEIGHT;
    let left = x - width / 2.0;
    let top = bottom - height;

    format!(
        r##"<g
  class="touch-marcato"
  transform="translate({left:.2} {top:.2}) scale({scale_x:.4} {scale_y:.4})"
>
  <path
    d="M 0.05,1.05 L 0.5,0.1 L 0.95,1.05"
    fill="none"
    stroke="#000000"
    stroke-width="0.14"
    stroke-linecap="round"
    stroke-linejoin="round"
  />
</g>"##
    )
}
