use macroquad::prelude::*;
use std::{f32::consts::PI, time::{Duration, Instant}};

const UPDATE_INTERVAL: Duration = Duration::from_millis(3000);

fn tile_to_color(tile: &u8) -> [u8; 4] {
    match tile {
        0 => [0xff, 0xff, 0xff, 0x00], // TRANSPARENT
        1 => [0xff, 0x00, 0x00, 0xaa], // RED
        2 => [0x00, 0xff, 0x00, 0xff], // GREEN
        3 => [0x00, 0x00, 0xff, 0xdd], // BLUE
        4 => [0xff, 0xff, 0x00, 0xff], // YELLOW
        5 => [0xff, 0x00, 0xff, 0xff], // MAGENTA
        6 => [0x00, 0xff, 0xff, 0xbb], // CYAN
        _ => panic!(),
    }
}

struct BoardView<'a> {
    tile_texture: &'a Texture2D,
    bg_texture: &'a Texture2D,
    material: Material,
    tintmap: Texture2D,
    width: u16,
    height: u16,
}
impl<'a> BoardView<'a> {
    fn new(tile_texture: &'a Texture2D, bg_texture: &'a Texture2D) -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: include_str!("./vertex.glsl"),
                fragment: include_str!("./fragment.glsl"),
            },
            MaterialParams {
                uniforms: vec![UniformDesc {
                    name: "tintmap_size".to_string(),
                    array_count: 1,
                    uniform_type: UniformType::Float2,
                }],
                textures: vec!["tile".to_string(), "bg".to_string(), "tintmap".to_string()],
                ..Default::default()
            },
        ).unwrap();

        let tintmap = Texture2D::empty();
        tintmap.set_filter(FilterMode::Nearest);

        Self {
            tile_texture,
            bg_texture,
            material,
            tintmap,
            width: 0,
            height: 0,
        }
    }

    /// More expensive when the size changes
    fn update_tintmap(&mut self, width: u16, height: u16, rgba8: &[u8]) {
        if self.width == width && self.height == height {
            self.tintmap.update_from_bytes(width as u32, height as u32, rgba8);
        } else {
            self.width = width;
            self.height = height;

            self.tintmap = Texture2D::from_rgba8(width, height, rgba8);
            self.tintmap.set_filter(FilterMode::Nearest);

            self.material.set_uniform("tintmap_size", vec2(self.width as f32, self.height as f32));
        }
    }

    fn draw(&mut self, x: f32, y: f32, w: f32, h: f32, rotation: Option<f32>) {
        // doesn't actually clone the texture, and it disappears after every frame
        self.material.set_texture("tintmap", self.tintmap.clone());
        self.material.set_texture("tile", self.tile_texture.clone());
        self.material.set_texture("bg", self.bg_texture.clone());

        gl_use_material(&self.material);
        match rotation {
            Some(rotation) => {
                draw_rectangle_ex(x, y, w, h, DrawRectangleParams {
                    rotation,
                    ..Default::default()
                });
            },
            None => draw_rectangle(x, y, w, h, BLACK),
        }
        gl_use_default_material();
    }

    fn size(&self) -> (usize, usize) {
        (self.width as usize, self.height as usize)
    }
}

fn generate_board() -> (u16, u16, Vec<u8>) {
    let width: u16 = rand::gen_range(5, 100);
    let height: u16 = rand::gen_range(5, 100);

    let mut tiles = Vec::with_capacity(width as usize * height as usize);
    for _ in 0..(width as usize * height as usize) {
        tiles.push(rand::gen_range(0, 7)); // Random tile values from
    }

    (width, height, tiles)
}

#[macroquad::main("Board Test")]
async fn main() {
    let tile_texture = Texture2D::from_file_with_format(include_bytes!("./tile.png"), None);
    tile_texture.set_filter(FilterMode::Nearest);

    let bg_texture = Texture2D::from_file_with_format(include_bytes!("./tile.png"), None);

    let mut board_view = BoardView::new(&tile_texture, &bg_texture);

    let mut time = Instant::now() - UPDATE_INTERVAL;
    loop {
        if time.elapsed() >= UPDATE_INTERVAL || is_key_pressed(KeyCode::Space) {
            let (width, height, tiles) = generate_board();
            board_view.update_tintmap(width, height, tiles.iter().map(|&tile| tile_to_color(&tile)).flatten().collect::<Vec<u8>>().as_slice());
            time = Instant::now();
        }

        clear_background(BLACK);

        let board_size = {
            let (board_width, board_height) = board_view.size();

            let tile_width = screen_width() as f32 / board_width as f32;
            let tile_height = screen_height() as f32 / board_height as f32;
            let tile_size = tile_width.min(tile_height);

            vec2(board_width as f32 * tile_size, board_height as f32 * tile_size)
        };

        draw_rectangle(0., 0., board_size.x, board_size.y, MAGENTA);

        // for _ in 0..100 {
            board_view.draw(
                0., 0.,
                board_size.x,
                board_size.y,
                Some(0.001),
            );
        // }

        draw_fps();

        next_frame().await;
    }
}
