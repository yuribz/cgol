use std::{collections::VecDeque, process::exit};

use macroquad::prelude::*;

const W_DIM: (i32, i32) = (1000, 1000);
const C_DIM: (i32, i32) = (25, 25);
const N_CELLS: (i32, i32) = (W_DIM.0 / C_DIM.0, W_DIM.1 / C_DIM.1);

fn window_conf() -> Conf {
    Conf {
        window_title: "CGOL".to_owned(),
        window_width: W_DIM.0,
        window_height: W_DIM.1,
        window_resizable: false, // Optional: lock window dimensions
        ..Default::default()
    }
}

struct Settings {
    paused: bool,
    frames_per_generation: u32,
}

#[derive(Clone, Copy)]
struct Cell {
    x: i32,
    y: i32,
    pub neighbors: u32
}

impl Cell {
    fn new(x: i32, y: i32, n: u32) -> Self {
        Cell {
            x,
            y,
            neighbors: n
        }
    }

    fn draw(&self) {
        draw_rectangle(
            self.x as f32, 
            self.y as f32, 
            C_DIM.0 as f32, 
            C_DIM.1 as f32, 
            WHITE
        );
    }

    fn calculate_neighbors(&self, grid: &GridArray) -> u32 {
        let mut coords = Vec::<(i32, i32)>::new();
        for a in -1..2 {
            for b in -1..2 {
                if a == 0 && b == 0 { continue }
                
                let x = (self.x / C_DIM.0) + a;
                let y = (self.y / C_DIM.1) + b;

                if x < 0 || x >= N_CELLS.0 || y < 0 || y >= N_CELLS.1 {
                    continue
                }

                coords.push((x, y))
            }
        }

        let mut neighbors = 0;
        for (x, y) in coords {
            neighbors += match grid[y as usize][x as usize] {
                Space::Empty(_) => 0,
                Space::Filled(_) => 1,
            }
        }

        neighbors
    }
}

#[derive(Clone, Copy)]
enum Space {
    Empty(Cell),
    Filled(Cell),
}

impl Space {
    pub fn draw(&self) {
        match self {
            Space::Empty(_) => {},
            Space::Filled(cell) => {
                cell.draw();
            },
        };
    }

    pub fn flip(&mut self) {
        match self {
            Space::Empty(cell) => {
                *self = Space::Filled(*cell);
            },
            Space::Filled(cell) => {
                *self = Space::Empty(*cell);
            },
        }
    }

    pub fn get_cell(&self) -> &Cell {
        match self {
            Space::Empty(cell) => cell,
            Space::Filled(cell) => cell,
        }
    }

    pub fn get_cell_mut(&mut self) -> &mut Cell {
        match self {
            Space::Empty(cell) => cell,
            Space::Filled(cell) => cell,
        }
    }

    pub fn to_string(&self) -> String {
        let cell = self.get_cell();
        let status = match self {
            Space::Empty(_) => "Empty",
            Space::Filled(_) => "Cell",
        };
        format!("space at x={} y={} status={} neighbors={}", cell.x, cell.y, status, cell.neighbors)
    }

    /// From Wikipedia (https://en.wikipedia.org/wiki/Conway%27s_Game_of_Life):<br>
    /// <ul>
    /// <li>Any live cell with fewer than two live neighbours dies, as if by underpopulation.</li>
    /// <li>Any live cell with two or three live neighbours lives on to the next generation.</li>
    /// <li>Any live cell with more than three live neighbours dies, as if by overpopulation.</li>
    /// <li>Any dead cell with exactly three live neighbours becomes a live cell, as if by reproduction.</li>
    /// </ul>
    fn live(&mut self) {
        match self {
            Space::Empty(cell) => {
                if cell.neighbors == 3 {
                    println!("{}: empty cell lived!", self.to_string());
                    self.flip();
                }
            },
            Space::Filled(cell) => {
                if cell.neighbors < 2 || cell.neighbors > 3 {
                    println!("{}: filled cell died!", self.to_string());
                    self.flip();
                }
            },
        }
    }

    pub fn to_empty(&mut self) {
        *self = Space::Empty(*self.get_cell());
    }
}

type GridArray = [[Space; N_CELLS.0 as usize]; N_CELLS.1 as usize];

fn cursor(grid: &mut GridArray) {
    let (x, y) = mouse_position();

    let x = (x / C_DIM.0 as f32).floor() * C_DIM.0 as f32;
    let y = (y / C_DIM.1 as f32).floor() * C_DIM.1 as f32;

    draw_rectangle(x, y, C_DIM.0 as f32, C_DIM.1 as f32, BLUE);

    if is_mouse_button_pressed(MouseButton::Left) {
        let (x, y) = ((x / C_DIM.0 as f32) as usize, (y / C_DIM.1 as f32) as usize);

        grid[y][x].flip();
    }
}

fn calculate_grid_neighbors(grid: &mut GridArray) {
    let mut neighbs = [[0; N_CELLS.0 as usize]; N_CELLS.1 as usize];
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            neighbs[y][x] = grid[y][x].get_cell().calculate_neighbors(grid);
        }
    }    

    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            grid[y][x].get_cell_mut().neighbors = neighbs[y][x];
        }
    }
}

fn draw_cells(grid: &GridArray) {
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            grid[y][x].draw();
        }
    }
}

fn live_all_cells(grid: &mut GridArray) {
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            grid[y][x].live();
        }
    }
}

fn controls(settings: &mut Settings, events: &mut VecDeque<Event>) {
    if is_key_pressed(KeyCode::Space) {
        (*settings).paused = !settings.paused;
    }

    if is_key_pressed(KeyCode::J) || is_key_pressed(KeyCode::Up) {
        (*settings).frames_per_generation += 1;
        (*settings).frames_per_generation = clamp(settings.frames_per_generation, 0, 165);
    }

    if is_key_pressed(KeyCode::K) || is_key_pressed(KeyCode::Down) {
        (*settings).frames_per_generation -= 1;
        (*settings).frames_per_generation = clamp(settings.frames_per_generation, 0, 165);
    }

    if is_key_pressed(KeyCode::Escape) {
        events.push_back(Event::Exit(0));
    }

    if is_key_pressed(KeyCode::C) {
        events.push_back(Event::Clear);
    }
}

fn clamp<T: Ord>(v: T, min: T, max: T) -> T {
    if v <= min {
        return min
    }
    if v >= max {
        return max
    }
    v
}

fn clear(grid: &mut GridArray) {
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            grid[y][x].to_empty();
        }
    }
}

enum Event {
    Exit(i32),
    Clear
}

#[macroquad::main(window_conf)]
async fn main() {
    let exit_code = {
        let mut grid: GridArray = std::array::from_fn(|y| {
            std::array::from_fn(|x| {
                Space::Empty(Cell::new(x as i32 * C_DIM.0, y as i32 * C_DIM.1, 0))
            })
        });

        grid[0][0] = Space::Filled(Cell::new(0, 0, 0));

        let mut settings = Settings {
            paused: true,
            frames_per_generation: 40
        };

        let mut frame: u64 = 0;
        let mut generation: u64 = 0;

        let mut events = VecDeque::<Event>::new();

        'main: loop {
            clear_background(BLACK);

            draw_cells(&grid);
            if !settings.paused && frame % settings.frames_per_generation as u64 == 0  {
                calculate_grid_neighbors(&mut grid);
                live_all_cells(&mut grid);
                generation += 1;
            }

            cursor(&mut grid);
            controls(&mut settings, &mut events);
            for event in events.drain(..) {
                match event {
                    Event::Exit(code) => break 'main code,
                    Event::Clear => clear(&mut grid),
                }
            }

            draw_fps();
            draw_text(format!("paused: {} (press SPACE to flip)", settings.paused), 0f32, 48f32, 32f32, WHITE);
            draw_text(format!("generation: {}", generation), 0f32, 96f32, 32f32, WHITE);
            draw_text(
                format!("frames per generation: {} (J to inc, K to dec)",
                settings.frames_per_generation),
                0f32, 
                144f32, 
                32f32, 
                WHITE
            );
            frame += 1;
            next_frame().await
        }
    };
    
    exit(exit_code);
}

