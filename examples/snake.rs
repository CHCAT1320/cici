use std::collections::VecDeque;

use cici::*;

const COLS: i32 = 20;
const ROWS: i32 = 14;
const CELL: f32 = 32.0;
const GRID_X: f32 = 32.0;
const GRID_Y: f32 = 96.0;

struct Game {
    snake: VecDeque<(i32, i32)>,
    dir: (i32, i32),
    next_dir: (i32, i32),
    food: (i32, i32),
    score: u32,
    best: u32,
    game_over: bool,
    paused: bool,
    timer: f32,
    step: f32,
    seed: u64,
}

impl Game {
    fn new() -> Self {
        let mut game = Self {
            snake: VecDeque::new(),
            dir: (1, 0),
            next_dir: (1, 0),
            food: (15, 7),
            score: 0,
            best: 0,
            game_over: false,
            paused: false,
            timer: 0.0,
            step: 0.14,
            seed: 0x9e37_79b9_7f4a_7c15,
        };
        game.reset();
        game
    }

    fn reset(&mut self) {
        self.snake.clear();
        let start_x = COLS / 2;
        let start_y = ROWS / 2;
        for offset in 0..4 {
            self.snake.push_back((start_x - offset, start_y));
        }
        self.dir = (1, 0);
        self.next_dir = (1, 0);
        self.score = 0;
        self.game_over = false;
        self.paused = false;
        self.timer = 0.0;
        self.step = 0.14;
        self.spawn_food();
    }

    fn random(&mut self) -> u64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed
    }

    fn spawn_food(&mut self) {
        loop {
            let x = (self.random() % COLS as u64) as i32;
            let y = (self.random() % ROWS as u64) as i32;
            if !self.snake.contains(&(x, y)) {
                self.food = (x, y);
                return;
            }
        }
    }

    fn set_dir(&mut self, dir: (i32, i32)) {
        if dir.0 != -self.dir.0 || dir.1 != -self.dir.1 {
            self.next_dir = dir;
        }
    }

    fn update(&mut self, dt: f32) {
        if self.paused || self.game_over {
            return;
        }
        self.timer += dt;
        while self.timer >= self.step {
            self.timer -= self.step;
            self.step_once();
            if self.game_over {
                break;
            }
        }
    }

    fn step_once(&mut self) {
        self.dir = self.next_dir;
        let head = self.snake.front().copied().unwrap_or((0, 0));
        let next = (head.0 + self.dir.0, head.1 + self.dir.1);

        if next.0 < 0 || next.1 < 0 || next.0 >= COLS || next.1 >= ROWS {
            self.finish();
            return;
        }
        if self.snake.iter().skip(1).any(|&cell| cell == next) {
            self.finish();
            return;
        }

        self.snake.push_front(next);
        if next == self.food {
            self.score += 1;
            self.best = self.best.max(self.score);
            self.step = (0.14 - self.score as f32 * 0.003).max(0.065);
            self.spawn_food();
        } else {
            self.snake.pop_back();
        }
    }

    fn finish(&mut self) {
        self.game_over = true;
        self.best = self.best.max(self.score);
    }
}

fn cell_center(cell: (i32, i32)) -> Vec2 {
    Vec2::new(
        GRID_X + (cell.0 as f32 + 0.5) * CELL,
        GRID_Y + (cell.1 as f32 + 0.5) * CELL,
    )
}

fn draw_centered(text: &str, center_x: f32, center_y: f32, size: f32, color: Color) {
    let metrics = measure_text(text, size);
    draw_text(
        text,
        center_x - metrics.width * 0.5,
        center_y - metrics.height * 0.5,
        size,
        color,
    );
}

fn draw_board(game: &Game) {
    for y in 0..ROWS {
        for x in 0..COLS {
            let color = if (x + y) % 2 == 0 {
                hex(0x0e1626)
            } else {
                hex(0x0b1220)
            };
            draw_rectangle(
                GRID_X + x as f32 * CELL,
                GRID_Y + y as f32 * CELL,
                CELL,
                CELL,
                color,
            );
        }
    }

    draw_rectangle_lines(
        GRID_X - 2.0,
        GRID_Y - 2.0,
        COLS as f32 * CELL + 4.0,
        ROWS as f32 * CELL + 4.0,
        2.0,
        hex(0x22304a),
    );

    let length = game.snake.len().max(1) as f32;
    for (index, &cell) in game.snake.iter().enumerate().rev() {
        let center = cell_center(cell);
        let shade = 0.35 + 0.65 * (1.0 - index as f32 / length);
        let color = Color::new(0.18 * shade + 0.02, 0.78 * shade + 0.12, 0.58 * shade + 0.18, 1.0);
        draw_rounded_rectangle(
            center.x - CELL * 0.5 + 2.0,
            center.y - CELL * 0.5 + 2.0,
            CELL - 4.0,
            CELL - 4.0,
            8.0,
            color,
        );
    }

    let food_center = cell_center(game.food);
    let pulse = 1.0 + (elapsed() * 6.0).sin() * 0.12;
    draw_circle(
        food_center.x,
        food_center.y,
        CELL * 0.34 * pulse,
        hex(0xff6b57),
    );
    draw_circle_lines(
        food_center.x,
        food_center.y,
        CELL * 0.42 * pulse,
        2.0,
        Color::new(1.0, 0.42, 0.34, 0.45),
    );

    if let Some(&head) = game.snake.front() {
        let center = cell_center(head);
        draw_rounded_rectangle(
            center.x - CELL * 0.5 + 1.0,
            center.y - CELL * 0.5 + 1.0,
            CELL - 2.0,
            CELL - 2.0,
            9.0,
            hex(0xffc93c),
        );
        let forward = Vec2::new(game.dir.0 as f32, game.dir.1 as f32);
        let side = Vec2::new(-forward.y, forward.x);
        for sign in [-1.0, 1.0] {
            let eye = center + forward * 5.0 + side * (6.0 * sign);
            draw_circle(eye.x, eye.y, 2.4, hex(0x101820));
            draw_circle(eye.x + 0.6, eye.y - 0.6, 0.8, WHITE);
        }
    }
}

fn draw_hud(game: &Game) {
    draw_rounded_rectangle(704.0, 96.0, 224.0, 448.0, 14.0, hex(0x141a2a));
    draw_rounded_rectangle_lines(704.0, 96.0, 224.0, 448.0, 14.0, 1.0, hex(0x2a3650));

    draw_text("SNAKE", 720.0, 118.0, 30.0, hex(0xffc93c));
    draw_text("SCORE", 720.0, 170.0, 14.0, GRAY);
    draw_text(&format!("{}", game.score), 720.0, 188.0, 42.0, WHITE);
    draw_text("BEST", 864.0, 170.0, 14.0, GRAY);
    draw_text(&format!("{}", game.best), 864.0, 188.0, 24.0, hex(0x34d399));

    draw_line(720.0, 250.0, 912.0, 250.0, 1.0, hex(0x2a3650));
    draw_text("LENGTH", 720.0, 270.0, 14.0, GRAY);
    draw_text(&format!("{}", game.snake.len()), 720.0, 288.0, 24.0, WHITE);
    draw_text("SPEED", 864.0, 270.0, 14.0, GRAY);
    draw_text(
        &format!("{:.0}", 1.0 / game.step),
        864.0,
        288.0,
        24.0,
        WHITE,
    );

    draw_text("MOVE", 720.0, 344.0, 14.0, GRAY);
    draw_text("WASD / ARROWS", 720.0, 364.0, 17.0, WHITE);
    draw_text("PAUSE", 720.0, 398.0, 14.0, GRAY);
    draw_text("SPACE", 720.0, 418.0, 17.0, WHITE);
    draw_text("RESTART", 720.0, 452.0, 14.0, GRAY);
    draw_text("R", 720.0, 472.0, 17.0, WHITE);
    draw_text("QUIT", 720.0, 506.0, 14.0, GRAY);
    draw_text("ESC", 720.0, 526.0, 17.0, WHITE);
}

fn main() {
    cici::run_state_with(
        Config::default()
            .with_title("cici snake")
            .with_size(960, 640)
            .with_resizable(false),
        Game::new(),
        |game| {
            let dt = dt().min(0.1);

            if is_key_pressed(Key::Escape) {
                request_quit();
            }
            if is_key_pressed(Key::R) {
                game.reset();
            }
            if is_key_pressed(Key::Space) {
                if game.game_over {
                    game.reset();
                } else {
                    game.paused = !game.paused;
                }
            }

            if !game.game_over && !game.paused {
                if is_key_pressed(Key::Up) || is_key_pressed(Key::W) {
                    game.set_dir((0, -1));
                }
                if is_key_pressed(Key::Down) || is_key_pressed(Key::S) {
                    game.set_dir((0, 1));
                }
                if is_key_pressed(Key::Left) || is_key_pressed(Key::A) {
                    game.set_dir((-1, 0));
                }
                if is_key_pressed(Key::Right) || is_key_pressed(Key::D) {
                    game.set_dir((1, 0));
                }
            }

            game.update(dt);

            clear_background(hex(0x080d18));
            draw_text("cici snake", GRID_X, 36.0, 32.0, WHITE);
            draw_text(
                "Eat the fruit. Don't hit the wall or yourself.",
                GRID_X,
                70.0,
                16.0,
                GRAY,
            );
            draw_board(game);
            draw_hud(game);
            draw_text(
                "WASD / Arrows to move    Space to pause    R to restart    Esc to quit",
                GRID_X,
                570.0,
                16.0,
                hex(0x94a3b8),
            );

            if game.game_over {
                draw_rectangle(
                    GRID_X,
                    GRID_Y,
                    COLS as f32 * CELL,
                    ROWS as f32 * CELL,
                    Color::new(0.0, 0.0, 0.0, 0.7),
                );
                draw_centered(
                    "GAME OVER",
                    GRID_X + COLS as f32 * CELL * 0.5,
                    GRID_Y + ROWS as f32 * CELL * 0.5 - 30.0,
                    48.0,
                    hex(0xff6b57),
                );
                draw_centered(
                    &format!("Score {}", game.score),
                    GRID_X + COLS as f32 * CELL * 0.5,
                    GRID_Y + ROWS as f32 * CELL * 0.5 + 24.0,
                    24.0,
                    WHITE,
                );
                draw_centered(
                    "Press R or Space to restart",
                    GRID_X + COLS as f32 * CELL * 0.5,
                    GRID_Y + ROWS as f32 * CELL * 0.5 + 62.0,
                    18.0,
                    GRAY,
                );
            } else if game.paused {
                draw_rectangle(
                    GRID_X,
                    GRID_Y,
                    COLS as f32 * CELL,
                    ROWS as f32 * CELL,
                    Color::new(0.0, 0.0, 0.0, 0.55),
                );
                draw_centered(
                    "PAUSED",
                    GRID_X + COLS as f32 * CELL * 0.5,
                    GRID_Y + ROWS as f32 * CELL * 0.5,
                    44.0,
                    hex(0xffc93c),
                );
                draw_centered(
                    "Press Space to continue",
                    GRID_X + COLS as f32 * CELL * 0.5,
                    GRID_Y + ROWS as f32 * CELL * 0.5 + 44.0,
                    18.0,
                    GRAY,
                );
            }
        },
    );
}
