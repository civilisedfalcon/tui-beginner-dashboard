/* From what i understand, I need a loop that does 3 things continiously:
 * - listen for Keyboard and Mouse Inputs
 * - update apps data
 * - draw a new state of the screen
 * */

use std::io;
use std::time::Duration;
//I will import some items to keep my code clean. I am not sure if i am using all of the items, but that is a optimization problem for tomorrows me.

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};

//Explicitely listing modules for learning
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame, Terminal,
};

use tokio::sync::mpsc; // 'mpsc' = Multi-Producer, Single-Consumer channel (The communication pipe)

use ratatui::backend::CrosstermBackend; // Needed for the backend setup

//Registering Modules
//This is almost like importing files?
pub mod calculator;
pub mod calendar;
pub mod clock;
pub mod currency;
pub mod data;
pub mod weather;

// I will use the struct defined in data.rs
use data::AppState;

/* In rust, many functions dont just return a value, they also return a `Result`
 * The ? at the end is a shortcut. It kinda means:
 * "If this function failed, stop immediately and return the error to the main function. If it succeeded, unwrap the result and let me continue."
 * `?` saves us from writing repetative code.
 * Reference: https://doc.rust-lang.org/std/result/
 */

//Async Main
//from what i understood from ddg, the standard "fn main" is too weak for async.
//So, I should use the 'tokio::main' macro to give it superpowers like threading, awaiting, etc
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    //entering raw mode tells the terminal to not process the keys and send it directly to rust.
    //normally, terminally waits for ENTER to send the budffered data, but this app needs it immediately.
    //why is there a '?' after the function?

    let mut stdout = io::stdout();
    //This creates a "handle"  to the terminal's standard output.

    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    // - EnterAlternateScreen creates a blank canvas(like opening vim and nano), to not mess up users terminal history
    // - Enable Mouse allows me to capture click events. (mouse clicks)

    let backend = CrosstermBackend::new(stdout);
    //I am taking the raw 'stdout' and giving it to the CrosstermBackend (it can understand complex
    //terminal command provided by the crossterm library)
    //I am not modifying this variable, I am giving it to terminal variable below
    //So, I am not using 'mut' with the variable

    let mut terminal = Terminal::new(backend)?;
    //I think this is where most of the logic is stored. It manages the buffer

    let (tx, mut rx) = mpsc::channel::<AppState>(10);
    // I am creating a channel to send data from the Backgrounf thread -> UI Thread
    // 'tx' transmitter foes to the workers and 'rx' (Reciever) stays with the main
    //
    // Why is 'tx' not 'mut'? because this is a spcial case in the 'tokio' library.
    // 'tx' is designed so that sending a message doesn't require "changing" the variable in a way that requres 'mut'
    // Analogy: its like a postbox, i dont need to rebuild the postbox to drop the letter in.
    //
    // As for  mpsc::channel::<AppState>(10), I am thinking of it as a pipe. 'main.rs' holds one end (rx)
    // and the background workers holds the other(tx)
    // 10 is the capacity of the pipe. It can hold 10 messages max. This prevents the worker from
    //    overwelming the UI

    let mut app_state = AppState::new();
    //Initialise the defailt state(all zeros and loadings...)

    //Background Workers (the backend)
    //tokio::spawn spins up a parallel task. It runs AT THE SAME TIME as the UI.
    //"move" is used to take ownership of the variable. It specifically grabs (tx) so the background thread owns it.
    //If i didnt use "move", rust would

    tokio::spawn(async move {
        loop {
            // Simulating fetching data
            // Later i will put a real http request here
            // for now, i am pretending that i for the data from the internet
            let simulated_weather = data::WeatherData {
                temperature: 25.6,
                status: "Sunny (Simulated)".to_string(),
                last_updated: chrono::Local::now().format("%H:%M:%S").to_string(),
                is_offline: true,
            };

            let simulated_currency = data::CurrencyData {
                usd_rate: 5.10,
                last_updated: chrono::Local::now().format("%H:%M:%S").to_string(),
            };

            // Sending data to main node
            let new_state = AppState {
                weather: simulated_weather,
                currency: simulated_currency,
            };

            //Sending data down the chanel
            //If the UI has stopped/closed/crashed, we stop the loop.
            if tx.send(new_state).await.is_err() {
                break;
            }

            //WAIT
            //Sleep for 10 seconds before "fetching" again
            tokio::time::sleep(Duration::from_secs(10)).await;
        }
    });

    //UI Loop (the frontend)
    loop {
        //checking for new data
        //try_recv() looks for new data WITHOUT waiting
        //If there is new data (OK), we update our state.
        //If not (Err), we keep the old state
        if let Ok(new_data) = rx.try_recv() {
            app_state = new_data;
        }

        // for drawing
        // The syntax |variable| { ... } defines a Closure. it is like a mini-function that doesn't have a name
        terminal.draw(|frame| {
            let area = frame.area();

            let main_layout = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3), //Top: Fixed height for the top title
                    Constraint::Min(0),    //Middle: the rest of the screen (expands)
                    Constraint::Length(4), //Bottom: Fixed height for currency
                ])
                .split(area); // Splitting the area i got from the frame

            // Middle layout (left coloumn vs Right coloumn)
            let middle_layout = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Percentage(50), //left Coloumn
                    Constraint::Percentage(50),
                ])
                .split(main_layout[1]);

            //Left Cloloumn split for Clock and Weather
            let left_col = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Percentage(40), //Clock Height
                    Constraint::Percentage(60), //Weather Height
                ])
                .split(middle_layout[0]);

            let right_col = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Percentage(50), //Calender Height
                    Constraint::Percentage(50), //Calculator Height
                ])
                .split(middle_layout[1]);

            // main_layout[0] is the Top area
            // main_layout[1] is the Middle area
            //  middle_layout[0] is the left-middle area
            //      left_col[0] is the top-left-middle area
            //      left_col[1] is the bottom-left-middlev area
            //  middle_layout[1] is the right-middle area
            //      right_col[0] is the top-right-middle area
            //      right_col[1] is the bottom-right-middle area
            // main_layout[2] is the Bottom area

            //Coloring them just to see the grid

            // Top Area
            frame.render_widget(
                Block::new()
                    .borders(Borders::ALL)
                    .title(" Async Dashboard ")
                    .style(Style::default().fg(Color::Red)),
                main_layout[0],
            );

            clock::draw(frame, left_col[0]);

            // I pass the specific data slice (&app_state.weather) to the draw function
            weather::draw(frame, left_col[1], &app_state.weather);

            calendar::draw(frame, right_col[0]);
            calculator::draw(frame, right_col[1]);

            currency::draw(frame, main_layout[2], &app_state.currency);
        })?;
        // The & in app_state.weather is a "Reference" (BORROW)
        // Without &: I am giving the data away. the 'draw' function would own it, and main.rs would lose it.
        // With &: I am just showing it. (allowing 'draw' function to borrow it.)

        //            frame.render_widget(
        //                Block::new().borders(Borders::ALL).title(" Calender "),
        //                right_col[0],
        //            );
        //
        //            frame.render_widget(
        //                Block::new().borders(Borders::ALL).title(" Calculator "),
        //                right_col[1],
        //            );
        //
        //            frame.render_widget(
        //                Block::new()
        //                    .borders(Borders::ALL)
        //                    .title(" Currency ")
        //                    .style(Style::default().fg(Color::Yellow)),
        //                main_layout[2],
        //            );

        //This is a paragraph widget (simple text) and I will dynamically format it to show the counter
        //In Rust, a name ending in !, is a Macro. Macros can take a variable number of arguments.
        //Functions, on the other hand, expect a fixed number of arguments
        //            let text = Paragraph::new(format!(
        //                "Welcome to the beginner dashbord! \n\n\
        //                    Counter: {} \n\n\
        //                    Press 'left'/'right' to change the count. \n\
        //                    Press 'q' to quit",
        //                counter
        //            ))
        //            .block(
        //                Block::default()
        //                    .borders(Borders::ALL)
        //                    .title(" Main Window "),
        //            ); //Add a border
        //
        //            frame.render_widget(text, area);
        //        })?;
        //Paragraph::new(...) creates a basic paragraph.
        //.block(...) attaches a block to it.
        //Block::default() creates a plain empty block.
        //.borders(Borders::ALL) modifies that block to have borders.
        //.title(...) modifies that block to have a title.

        //Event Handling
        //I will check (poll) for an event every 16ms (around 60fps)
        if event::poll(std::time::Duration::from_millis(16))? {
            //if an event exist, I will read it.
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
                    break;
                }
            }
        }
    }

    //Cleanup
    // If i dont do this, the terminal stays broken
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;

    terminal.show_cursor()?;

    Ok(())
}
