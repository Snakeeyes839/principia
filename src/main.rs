use std::process;
use std::error::Error;
use principia::vector;
use iced::widget::{row, column, container, button, text, text_input};
use plotters::prelude::*;
use plotters_iced2::{Chart, ChartWidget, DrawingBackend, ChartBuilder};

fn main() -> iced::Result {
    if let Err(e) = run() {
        eprintln!("An error occurred on run: {e}");
        process::exit(1);
    }
    
    iced::run(Principia::update, Principia::view)
}

#[derive(Debug, Clone)]
enum Message {
  AddPositionVector,
  UpdatedI(String),
  UpdatedJ(String),
  UpdatedK(String),
}

struct Principia {
    test_value: String,
    has_vector: bool,
    vector: vector::PositionVector,
    i: String,
    j: String,
    k: String,
    graph: MyChart,
}

impl Default for Principia {
    fn default() -> Self {
        Self {
            test_value: String::new(),
            has_vector: false,
            vector: vector::PositionVector::new(),
            i: String::new(),
            j: String::new(),
            k: String::new(),
            graph: MyChart::new(),
        }
    }
}

struct MyChart {
    vector: vector::PositionVector,
}

impl Chart<Message> for MyChart {
    type State = ();
    fn build_chart<DB:DrawingBackend>(&self, _state: &Self::State, mut builder: ChartBuilder<DB>) {
        let (i, j, k) = self.vector.get_unit_vector();

        let i = i as f32;
        let j = j as f32;
        let k = k as f32;

        let x_axis = if i.is_sign_positive() {
            (0.0..i+1.0).step(0.1)
        } else {
            (i-1.0..0.0).step(0.1)
        };
        let y_axis = if j.is_sign_positive() {
            (0.0..j+1.0).step(0.1)
        } else {
            (j-1.0..0.0).step(0.1)
        };
        let z_axis = if k.is_sign_positive() {
            (0.0..k+1.0).step(0.1)
        } else {
            (k-1.0..0.0).step(0.1)
        };

        let mut builder = builder
            .caption("Position Vector", ("sans-serif", 20).into_font())
            .margin(5)
            .x_label_area_size(30)
            .y_label_area_size(30)
            .build_cartesian_3d(x_axis, y_axis, z_axis)
            .expect("failed to build chart");

        builder.configure_axes()
               .draw()
               .expect("failed to draw chart axes");
        
        // Create the x-component
        builder
            .draw_series(LineSeries::new(
                vec![(0.0, 0.0, 0.0), (i, 0.0, 0.0)],
                &RED,
            ).point_size(2))
            .expect("failed to draw series")
            .label("x")
            .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &RED));
        
        // Create the y-component
        builder
            .draw_series(LineSeries::new(
                //vec![(i, 0.0, 0.0), (i, j, 0.0)],
                vec![(0.0, 0.0, 0.0), (0.0, j, 0.0)],
                &BLUE,
            ).point_size(2))
            .expect("failed to draw series")
            .label("y")
            .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &BLUE));

        // Create the z-component
        builder
            .draw_series(LineSeries::new(
                //vec![(i, j, 0.0), (i, j, k)],
                vec![(0.0, 0.0, 0.0), (0.0, 0.0, k)],
                &GREEN,
            ).point_size(2))
            .expect("failed to draw series")
            .label("z")
            .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &GREEN));
            
        // Create the vector
        builder
            .draw_series(LineSeries::new(
                vec![(0.0, 0.0, 0.0), (i as f32, j as f32, k as f32)],
                &BLACK,
            ).point_size(4))
            .expect("failed to draw series")
            .label("vector")
            .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &BLACK));
            
        // Create the cross-product vector
        builder
            .draw_series(LineSeries::new(
                vec![(0.0, 0.0, 0.0), (i as f32, j as f32, k as f32)],
                &BLACK,
            ).point_size(4))
            .expect("failed to draw series")
            .label("vector")
            .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &BLACK));

        builder
            .configure_series_labels()
            .background_style(&WHITE.mix(0.8))
            .border_style(&BLACK)
            .draw()
            .expect("failed to configure series labels");
    }
}

impl MyChart {
   fn new() -> Self {
        Self {
            vector: vector::PositionVector::new(),
        }
    }

    fn update_vector(&mut self, v: vector::PositionVector) {
        self.vector = v;
    }

    fn view(&self) -> iced::Element<'_, Message> {
        let chart = ChartWidget::new(self)
            .width(iced::Length::Fixed(650.0))
            .height(iced::Length::Fixed(650.0));

        chart.into()
    }
}

impl Principia {
    fn view(&self) -> iced::Element<'_, Message> {

        let mut column_content = column![
            text(self.test_value.to_string()),
        ];

        let mut row_content = row![
            button("Create Vector").on_press(Message::AddPositionVector), 
        ];

        if self.has_vector {
            row_content = row_content.push(text_input("0", &self.i).width(60).on_input(Message::UpdatedI));
            row_content = row_content.push(text_input("0", &self.j).width(60).on_input(Message::UpdatedJ));
            row_content = row_content.push(text_input("0", &self.k).width(60).on_input(Message::UpdatedK));

            column_content = column_content.push(self.graph.view());
        }

        column_content = column_content.push(row_content);

        container(column_content).center_x(iced::Fill)
                                 .center_y(iced::Fill)
                                 .into()
    }

    fn update(&mut self, message: Message) {
        match message {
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
                        self.graph.update_vector(self.vector);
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
                        self.graph.update_vector(self.vector);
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
                        self.graph.update_vector(self.vector);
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
        _err => 0.0,
    }
}

fn run() -> Result<(), Box<dyn Error>> {
 //   let mut vector1 = vector::PositionVector::new();
 //   let mut vector2 = vector::PositionVector::new();

 //   vector1.set_magnitude_and_angles(15.0, -45.0, 0.0);
	//vector2.set_magnitude_and_angles(8.51, 45.0, 0.0);

 //   println!("vector1: {vector1}");
 //   println!("vector2: {vector2}");

    Ok (())
}
