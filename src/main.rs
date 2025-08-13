use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::{Point, Rect};
use sdl2::render::Canvas;
use sdl2::video::Window;
use sdl2::Sdl;
use rand::Rng;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const WINDOW_WIDTH: u32 = 800;
const WINDOW_HEIGHT: u32 = 800;

const ROAD_WIDTH: i32 = 100;
const LANE_WIDTH: i32 = ROAD_WIDTH / 2;

const VEHICLE_LENGTH: i32 = 30;
const SAFETY_GAP: i32 = 10;
const VEHICLE_VELOCITY: i32 = 2;

const TRAFFIC_LIGHT_GREEN_TIME: u64 = 5000; // milliseconds
const TRAFFIC_LIGHT_RED_TIME: u64 = 5000;   // milliseconds

// Directions vehicles can come from
#[derive(Debug, Copy, Clone, PartialEq)]
enum Direction {
    North,
    South,
    East,
    West,
}

// Possible turns at intersection
#[derive(Debug, Copy, Clone)]
enum Turn {
    Left,
    Straight,
    Right,
}

// Traffic Light states
#[derive(Debug, Copy, Clone, PartialEq)]
enum LightState {
    Red,
    Green,
}

#[derive(Debug)]
struct TrafficLight {
    position: Point,
    state: LightState,
    last_change: Instant,
    green_duration: Duration,
    red_duration: Duration,
}

impl TrafficLight {
    fn new(position: Point) -> Self {
        Self {
            position,
            state: LightState::Red,
            last_change: Instant::now(),
            green_duration: Duration::from_millis(TRAFFIC_LIGHT_GREEN_TIME),
            red_duration: Duration::from_millis(TRAFFIC_LIGHT_RED_TIME),
        }
    }

    fn update(&mut self) {
        let elapsed = self.last_change.elapsed();
        match self.state {
            LightState::Green => {
                if elapsed >= self.green_duration {
                    self.state = LightState::Red;
                    self.last_change = Instant::now();
                }
            }
            LightState::Red => {
                if elapsed >= self.red_duration {
                    self.state = LightState::Green;
                    self.last_change = Instant::now();
                }
            }
        }
    }

    fn color(&self) -> Color {
        match self.state {
            LightState::Green => Color::GREEN,
            LightState::Red => Color::RED,
        }
    }
}

#[derive(Debug)]
struct Vehicle {
    position: Point,
    direction: Direction,
    turn: Turn,
    color: Color,
    velocity: i32,
    stopped: bool,
}

impl Vehicle {
    fn new(spawn_point: Point, direction: Direction, turn: Turn) -> Self {
        // Choose color based on turn
        let color = match turn {
            Turn::Left => Color::RGB(255, 0, 0),      // Red for left
            Turn::Straight => Color::RGB(0, 255, 0),  // Green for straight
            Turn::Right => Color::RGB(255, 255, 0),   // Yellow for right
        };

        Self {
            position: spawn_point,
            direction,
            turn,
            color,
            velocity: VEHICLE_VELOCITY,
            stopped: false,
        }
    }

    // Move vehicle forward by velocity if not stopped
    fn update_position(&mut self) {
        if self.stopped {
            return;
        }

        match self.direction {
            Direction::North => self.position.y -= self.velocity,
            Direction::South => self.position.y += self.velocity,
            Direction::East => self.position.x += self.velocity,
            Direction::West => self.position.x -= self.velocity,
        }
    }

    // Simple bounding rect for vehicle (rectangle facing direction)
    fn rect(&self) -> Rect {
        match self.direction {
            Direction::North | Direction::South => {
                Rect::new(self.position.x, self.position.y, LANE_WIDTH as u32, VEHICLE_LENGTH as u32)
            }
            Direction::East | Direction::West => {
                Rect::new(self.position.x, self.position.y, VEHICLE_LENGTH as u32, LANE_WIDTH as u32)
            }
        }
    }
}

// Lane structure with a queue of vehicles
struct Lane {
    direction: Direction,
    vehicles: VecDeque<Vehicle>,
    spawn_point: Point,
    max_capacity: usize,
}

impl Lane {
    fn new(direction: Direction, spawn_point: Point) -> Self {
        let lane_length = 300; // Example lane length
        let max_capacity = (lane_length / (VEHICLE_LENGTH + SAFETY_GAP)) as usize;
        Self {
            direction,
            vehicles: VecDeque::new(),
            spawn_point,
            max_capacity,
        }
    }

    // Check if we can safely spawn a vehicle
    fn can_spawn(&self) -> bool {
        if let Some(last_vehicle) = self.vehicles.back() {
            // Calculate distance to last vehicle spawn point
            let dist = match self.direction {
                Direction::North => last_vehicle.position.y - self.spawn_point.y,
                Direction::South => self.spawn_point.y - last_vehicle.position.y,
                Direction::East => self.spawn_point.x - last_vehicle.position.x,
                Direction::West => last_vehicle.position.x - self.spawn_point.x,
            };
            dist.abs() > VEHICLE_LENGTH + SAFETY_GAP
        } else {
            true
        }
    }
}

// The main simulation struct containing everything
struct Simulation {
    lanes: Vec<Lane>,
    traffic_lights: Vec<TrafficLight>,
    canvas: Canvas<Window>,
    sdl_context: Sdl,
}

impl Simulation {
    fn new() -> Self {
        let sdl_context = sdl2::init().unwrap();
        let video_subsystem = sdl_context.video().unwrap();
        let window = video_subsystem
            .window("Road Intersection", WINDOW_WIDTH, WINDOW_HEIGHT)
            .position_centered()
            .build()
            .unwrap();
        let canvas = window.into_canvas().present_vsync().build().unwrap();

        // Define spawn points (approximate, depends on lane)
        let lanes = vec![
            Lane::new(Direction::North, Point::new(WINDOW_WIDTH as i32 / 2 - LANE_WIDTH / 2, WINDOW_HEIGHT as i32)),
            Lane::new(Direction::South, Point::new(WINDOW_WIDTH as i32 / 2 + LANE_WIDTH / 2, 0)),
            Lane::new(Direction::West, Point::new(WINDOW_WIDTH as i32, WINDOW_HEIGHT as i32 / 2 - LANE_WIDTH / 2)),
            Lane::new(Direction::East, Point::new(0, WINDOW_HEIGHT as i32 / 2 + LANE_WIDTH / 2)),
        ];

        // Traffic lights positions (at lane entrances)
        let traffic_lights = vec![
            TrafficLight::new(Point::new(WINDOW_WIDTH as i32 / 2 - LANE_WIDTH, WINDOW_HEIGHT as i32 / 2 + ROAD_WIDTH / 2)), // South to North left lane
            TrafficLight::new(Point::new(WINDOW_WIDTH as i32 / 2 + LANE_WIDTH, WINDOW_HEIGHT as i32 / 2 - ROAD_WIDTH / 2)), // North to South right lane
            TrafficLight::new(Point::new(WINDOW_WIDTH as i32 / 2 + ROAD_WIDTH / 2, WINDOW_HEIGHT as i32 / 2 - LANE_WIDTH)), // West to East top lane
            TrafficLight::new(Point::new(WINDOW_WIDTH as i32 / 2 - ROAD_WIDTH / 2, WINDOW_HEIGHT as i32 / 2 + LANE_WIDTH)), // East to West bottom lane
        ];

        Self {
            lanes,
            traffic_lights,
            canvas,
            sdl_context,
        }
    }

    // Spawn vehicle with random turn on specified lane
    fn spawn_vehicle(&mut self, direction: Direction) {
        let mut rng = rand::thread_rng();
        let turn = match rng.gen_range(0..3) {
            0 => Turn::Left,
            1 => Turn::Straight,
            _ => Turn::Right,
        };

        // Find lane corresponding to direction
        let lane_index = self.lanes.iter().position(|lane| lane.direction == direction);
        if let Some(i) = lane_index {
            if self.lanes[i].vehicles.len() < self.lanes[i].max_capacity && self.lanes[i].can_spawn() {
                let spawn_point = self.lanes[i].spawn_point;
                let vehicle = Vehicle::new(spawn_point, direction, turn);
                self.lanes[i].vehicles.push_back(vehicle);
            }
        }
    }

    // Update traffic lights
    fn update_traffic_lights(&mut self) {
        for light in &mut self.traffic_lights {
            light.update();
        }
    }

    // Update all vehicles: move if light is green and safety distance ok
    fn update_vehicles(&mut self) {
        for lane in &mut self.lanes {
            // For simplicity, vehicles move if traffic light for that lane is green
            let light_green = true; // You will map this better later

            for i in 0..lane.vehicles.len() {
                let vehicle = &mut lane.vehicles[i];

                // Check traffic light: stop if red and vehicle near intersection
                // This part needs refinement based on vehicle position and light position
                if !light_green {
                    vehicle.stopped = true;
                } else {
                    // Check safety distance with vehicle in front
                    if i > 0 {
                        let front_vehicle = &lane.vehicles[i - 1];
                        let dist = match lane.direction {
                            Direction::North => front_vehicle.position.y - vehicle.position.y,
                            Direction::South => vehicle.position.y - front_vehicle.position.y,
                            Direction::East => vehicle.position.x - front_vehicle.position.x,
                            Direction::West => front_vehicle.position.x - vehicle.position.x,
                        };

                        if dist < VEHICLE_LENGTH + SAFETY_GAP {
                            vehicle.stopped = true;
                        } else {
                            vehicle.stopped = false;
                        }
                    } else {
                        vehicle.stopped = false;
                    }
                }

                vehicle.update_position();
            }

            // Remove vehicles that went off screen (simple cleanup)
            lane.vehicles.retain(|v| {
                v.position.x >= 0 && v.position.x <= WINDOW_WIDTH as i32 && v.position.y >= 0 && v.position.y <= WINDOW_HEIGHT as i32
            });
        }
    }

    // Render roads, vehicles, traffic lights
    fn render(&mut self) {
        self.canvas.set_draw_color(Color::RGB(50, 50, 50));
        self.canvas.clear();

        // Draw roads (horizontal and vertical)
        self.canvas.set_draw_color(Color::RGB(100, 100, 100));
        let road_h = Rect::new(0, (WINDOW_HEIGHT / 2 - ROAD_WIDTH as u32 / 2) as i32, WINDOW_WIDTH, ROAD_WIDTH as u32);
        let road_v = Rect::new((WINDOW_WIDTH / 2 - ROAD_WIDTH as u32 / 2) as i32, 0, ROAD_WIDTH as u32, WINDOW_HEIGHT);
        self.canvas.fill_rect(road_h).unwrap();
        self.canvas.fill_rect(road_v).unwrap();

        // Draw lanes (optional: lane lines)
        self.canvas.set_draw_color(Color::RGB(255, 255, 255));
        // vertical lane lines
        self.canvas.draw_line(
            Point::new(WINDOW_WIDTH as i32 / 2 - LANE_WIDTH, 0),
            Point::new(WINDOW_WIDTH as i32 / 2 - LANE_WIDTH, WINDOW_HEIGHT as i32),
        ).unwrap();
        self.canvas.draw_line(
            Point::new(WINDOW_WIDTH as i32 / 2 + LANE_WIDTH, 0),
            Point::new(WINDOW_WIDTH as i32 / 2 + LANE_WIDTH, WINDOW_HEIGHT as i32),
        ).unwrap();

        // horizontal lane lines
        self.canvas.draw_line(
            Point::new(0, WINDOW_HEIGHT as i32 / 2 - LANE_WIDTH),
            Point::new(WINDOW_WIDTH as i32, WINDOW_HEIGHT as i32 / 2 - LANE_WIDTH),
        ).unwrap();
        self.canvas.draw_line(
            Point::new(0, WINDOW_HEIGHT as i32 / 2 + LANE_WIDTH),
            Point::new(WINDOW_WIDTH as i32, WINDOW_HEIGHT as i32 / 2 + LANE_WIDTH),
        ).unwrap();

        // Draw traffic lights
        for light in &self.traffic_lights {
            self.canvas.set_draw_color(light.color());
            let rect = Rect::new(light.position.x - 10, light.position.y - 10, 20, 20);
            self.canvas.fill_rect(rect).unwrap();
        }

        // Draw vehicles
        for lane in &self.lanes {
            for vehicle in &lane.vehicles {
                self.canvas.set_draw_color(vehicle.color);
                let rect = vehicle.rect();
                self.canvas.fill_rect(rect).unwrap();
            }
        }

        self.canvas.present();
    }

    // Run the main simulation loop
    fn run(&mut self) {
        let mut event_pump = self.sdl_context.event_pump().unwrap();

        'running: loop {
            for event in event_pump.poll_iter() {
                match event {
                    Event::Quit { .. } => break 'running,
                    Event::KeyDown { keycode: Some(Keycode::Escape), .. } => break 'running,
                    Event::KeyDown { keycode: Some(key), .. } => {
                        match key {
                            Keycode::Up => self.spawn_vehicle(Direction::South),
                            Keycode::Down => self.spawn_vehicle(Direction::North),
                            Keycode::Left => self.spawn_vehicle(Direction::East),
                            Keycode::Right => self.spawn_vehicle(Direction::West),
                            Keycode::R => {
                                let mut rng = rand::thread_rng();
                                let dir = match rng.gen_range(0..4) {
                                    0 => Direction::North,
                                    1 => Direction::South,
                                    2 => Direction::East,
                                    _ => Direction::West,
                                };
                                self.spawn_vehicle(dir);
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }

            self.update_traffic_lights();
            self.update_vehicles();
            self.render();

            // Delay to cap FPS (~60 FPS)
            std::thread::sleep(Duration::from_millis(16));
        }
    }
}

fn main() {
    let mut sim = Simulation::new();
    sim.run();
}
