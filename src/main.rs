#![allow(unused_must_use)]
#![allow(dead_code)]
#![allow(non_snake_case)]

extern crate sdl3;
extern crate glam;
extern crate rand;

mod geo_engine;
mod gfx_engine;

use geo_engine::*;
use gfx_engine::ScreenTri;

use sdl3::pixels::Color;
use sdl3::keyboard::Keycode;
use sdl3::event::Event::KeyDown;

use glam::Vec3;

#[derive(Clone, Copy)]
pub struct PreRenderData {
    SCREEN_WIDTH: u16,
    SCREEN_HEIGHT: u16,
    FRUSTUM_INSET: f32,
    CLIPDIST: f32
}
impl Default for PreRenderData {
    fn default() -> Self {
        Self {
            SCREEN_WIDTH: 1600,
            SCREEN_HEIGHT: 900,
            FRUSTUM_INSET: -1.,
            CLIPDIST: 1.
        }
    }
}

#[derive(Default)]
pub struct GfxPipe<'a> {
    geometry: Vec<&'a mut Mesh>,
    cameras: Vec<&'a mut Camera>,
    mat_lib: MaterialLibrary,
    PRE_DATA: PreRenderData
}

const MOVE_SPEED: f32 = 1.;

pub fn start(title: &str, pipe: &mut GfxPipe, update: impl Fn(f32, &mut GfxPipe, &mut sdl3::EventPump, &mut sdl3::EventSubsystem)) {
    let pre_data = pipe.PRE_DATA;

    let sdl = sdl3::init().unwrap();
    let vsub = sdl.video().unwrap();
    let window = vsub.window(title, pre_data.SCREEN_WIDTH as u32, pre_data.SCREEN_HEIGHT as u32).resizable().build().unwrap();
    let mut canvas = window.into_canvas();
    let texture_creator = canvas.texture_creator();
    let pixel_format = canvas.default_pixel_format();
    let context = gfx_engine::ShaderContext::new(vec![gfx_engine::Light {position: Vec3::ZERO, direction: Vec3::ONE.normalize(), color: sdl3::pixels::Color::WHITE},
                                                                     gfx_engine::Light {position: Vec3::ZERO, direction: Vec3 {x: 1./f32::sqrt(2.), y: 1./f32::sqrt(2.), z: -1./f32::sqrt(2.)}, color: sdl3::pixels::Color::GREEN}]);

    let mut render_surf = gfx_engine::Surface::new(pre_data.SCREEN_WIDTH, pre_data.SCREEN_HEIGHT, pixel_format, &texture_creator);

    let mut first_frame = true;
    let mut event_pump = sdl.event_pump().unwrap();
    'gl: loop {
        if first_frame {
            sdl.mouse().set_relative_mouse_mode(canvas.window(), true);
            sdl.mouse().warp_mouse_in_window(canvas.window(), (pre_data.SCREEN_WIDTH/2) as f32, (pre_data.SCREEN_HEIGHT/2) as f32);
            sdl.mouse().show_cursor(false);
            first_frame = false;
        }
        let _start_frametime = std::time::Instant::now();

        event_pump.pump_events();
        let mut subsystem = sdl.event().unwrap();

        update(0.01666666667, pipe, &mut event_pump, &mut subsystem);

        if subsystem.peek_events::<Vec<sdl3::event::Event>>(1024).iter().any(|event| matches!(event, sdl3::event::Event::Quit { .. })) {
            break 'gl;
        }
        
        let mut screen_tris = pipe.geometry.iter()
                                                                         .flat_map(|mesh| pipe.cameras[0].project_mesh(*mesh))
                                                                         .collect::<Vec<ScreenTri>>();

        // Draw the projected geometry to the render surface
        render_surf.render_tris(&mut screen_tris, &pipe.mat_lib.materials, &context);

    // Present the scene and FPS Timestep
        canvas.set_draw_color(Color::BLACK);
        canvas.clear();
        canvas.copy(&render_surf.render_tex, None, None);
        canvas.present();

    }
    
}

fn main() {    
    //Read the OBJ file's data
    let uwb = std::env::current_dir().unwrap();
    let path_prefix = uwb.to_str().unwrap();
    let local_path = "/resources/Leviathan";

    let mut pipe = GfxPipe::default();
    let mut whale = Mesh::from_obj(path_prefix, local_path, Vec3::new(0., 0., 0.), &mut pipe.mat_lib);
    whale.transform.rotate(0, 90.);
    pipe.geometry.push(&mut whale);
    let mut viewer = Camera::new(Vec3::new(20., 0., -20.), 2.5, pipe.PRE_DATA.SCREEN_WIDTH as u32, pipe.PRE_DATA.SCREEN_HEIGHT as u32,
                                         1000., pipe.PRE_DATA.CLIPDIST, pipe.PRE_DATA.FRUSTUM_INSET);
    pipe.cameras.push(&mut viewer);
    start("Raster Renderer", &mut pipe, event_tick);
}

fn event_tick(d_secs: f32, pipe: &mut GfxPipe, event_pump: &mut sdl3::EventPump, event_sub: &mut sdl3::EventSubsystem) {
    for event in event_pump.poll_iter() {match event {
        sdl3::event::Event::KeyDown { keycode: Some(Keycode::Escape), .. } => event_sub.push_event(sdl3::event::Event::Quit { timestamp: 0 }).unwrap(),
        sdl3::event::Event::MouseMotion { xrel, yrel, .. } => {pipe.cameras[0].transform.rotate(1, xrel as f32 * 1.);
                                                                            pipe.cameras[0].transform.rotate(0, yrel as f32 * -1.);
                                                                            pipe.cameras[0].update_frustum_planes();},
        KeyDown { keycode: Some(Keycode::Right), .. } => {pipe.cameras[0].transform.rotate(1, 5.); pipe.cameras[0].update_frustum_planes();},
        KeyDown { keycode: Some(Keycode::W), .. } => {let fwd = pipe.cameras[0].transform.forward; pipe.cameras[0].transform.offset(fwd * MOVE_SPEED); pipe.cameras[0].update_frustum_planes();},
        KeyDown { keycode: Some(Keycode::S), .. } => {let fwd = pipe.cameras[0].transform.forward; pipe.cameras[0].transform.offset(fwd * -MOVE_SPEED); pipe.cameras[0].update_frustum_planes();},
        KeyDown { keycode: Some(Keycode::A), .. } => {let rgt = pipe.cameras[0].transform.right; pipe.cameras[0].transform.offset(rgt * -MOVE_SPEED); pipe.cameras[0].update_frustum_planes();},
        KeyDown { keycode: Some(Keycode::D), .. } => {let rgt = pipe.cameras[0].transform.right; pipe.cameras[0].transform.offset(rgt * MOVE_SPEED); pipe.cameras[0].update_frustum_planes();},
        _ => {},
    }}
}