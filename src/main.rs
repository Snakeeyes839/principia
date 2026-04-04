use std::process;
use std::error::Error;
use principia::vector;
use iced::application;
use iced::widget::{row, container, button, text, text_input};
use iced::{Fill, Element};
//use principia::sigfig;

const WINDOW_INITIAL_WIDTH: u32 = 1000;
const WINDOW_INITIAL_HEIGHT: u32 = 600;

fn main() -> iced::Result {
    if let Err(e) = run() {
        eprintln!("An error occurred on run: {e}");
        process::exit(1);
    }
    
    iced::run(Principia::update, Principia::view)
}

#[derive(Debug, Clone)]
enum Message {
  Pressed,
  AddPositionVector,
  UpdatedI(String),
  UpdatedJ(String),
  UpdatedK(String),
}

struct Principia {
    window_size: (u32, u32),
    test_value: String,
    has_vector: bool,
    vector: vector::PositionVector,
    i: String,
    j: String,
    k: String,
}

impl Default for Principia {
    fn default() -> Self {
        Self {
            window_size: (WINDOW_INITIAL_WIDTH, WINDOW_INITIAL_HEIGHT),
            test_value: String::new(),
            has_vector: false,
            vector: vector::PositionVector::new(),
            i: String::new(),
            j: String::new(),
            k: String::new(),
        }
    }
}

impl Principia {
    fn view(&self) -> iced::Element<'_, Message> {
        let mut content = row![
                text(self.test_value.to_string()), 
                button("Press Me").on_press(Message::AddPositionVector), 
            ];

        if self.has_vector {
            content = content.push(text_input("0", &self.i).width(60).on_input(Message::UpdatedI));
            content = content.push(text_input("0", &self.j).width(60).on_input(Message::UpdatedJ));
            content = content.push(text_input("0", &self.k).width(60).on_input(Message::UpdatedK));
        }

        container(content).center_x(Fill)
                          .center_y(Fill)
                          .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Pressed => self.test_value = "PRESSED!".to_string(),
            Message::AddPositionVector => {
                self.has_vector = true;
                self.vector.set_unit_vector(1.0, 2.0, 3.0);
            }
            Message::UpdatedI(user_str) => {
                match update_unit_vector_value(&user_str) {
                    Ok(s) => {
                        self.i = s;
                        let i = try_string_to_f64(&self.i);
                        let j = try_string_to_f64(&self.j);
                        let k = try_string_to_f64(&self.k);
                        self.vector.set_unit_vector(i, j, k);
                        self.test_value = format!("{}", self.vector);
                    },
                    Err(s) => self.i = s,
                };
            }
            Message::UpdatedJ(user_str) => {
                match update_unit_vector_value(&user_str) {
                    Ok(s) => {
                        self.j = s;
                        let i = try_string_to_f64(&self.i);
                        let j = try_string_to_f64(&self.j);
                        let k = try_string_to_f64(&self.k);
                        self.vector.set_unit_vector(i, j, k);
                        self.test_value = format!("{}", self.vector);
                    },
                    Err(s) => self.j = s,
                };
            }
            Message::UpdatedK(user_str) => {
                match update_unit_vector_value(&user_str) {
                    Ok(s) => {
                        self.k = s;
                        let i = try_string_to_f64(&self.i);
                        let j = try_string_to_f64(&self.j);
                        let k = try_string_to_f64(&self.k);
                        self.vector.set_unit_vector(i, j, k);
                        self.test_value = format!("{}", self.vector);
                    },
                    Err(s) => self.k = s,
                };
            }
        }
    }
}

fn update_unit_vector_value(val_str: &String) -> Result<String, String> {
    let mut s = val_str.clone();
    if !s.parse::<f64>().is_ok(){
        s.pop();
        Err(s)
    }
    else {
        Ok(s)
    }
}

fn try_string_to_f64(val_str: &String) -> f64 {
    match val_str.parse::<f64>() {
        Ok(num) => num,
        _Err => 0.0,
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut vector1 = vector::PositionVector::new();
    let mut vector2 = vector::PositionVector::new();

    vector1.set_magnitude_and_angles(15.0, -45.0, 0.0);
	vector2.set_magnitude_and_angles(8.51, 45.0, 0.0);

    println!("vector1: {vector1}");
    println!("vector2: {vector2}");

    Ok (())
}
