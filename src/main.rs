/* From what i understand, I need a loop that does 3 things continiously:
 * - listen for Keyboard and Mouse Inputs
 * - update apps data
 * - draw a new state of the screen
 * */

use std::io;

//I will import some items to keep my code clean. I am not sure if i am using all of the items, but that is a optimization problem for tomorrows me.

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};

use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
};

/* In rust, many functions dont just return a value, they also return a `Result`
 * The ? at the end is a shortcut. It kinda means:
 * "If this function failed, stop immediately and return the error to the main function. If it succeeded, unwrap the result and let me continue."
 * `?` saves us from writing repetative code.
 * Reference: https://doc.rust-lang.org/std/result/
 */

fn main() -> Result<(), Box<dyn std::error::Error>> {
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

    let mut counter = 0;
    //this variable tracks what happens in the app.
    //later, it will be used to hold Time, weather data, etc

    loop {
        // for drawing
        // The syntax |variable| { ... } defines a Closure. it is like a mini-function that doesn't have a name
        terminal.draw(|frame| {
            let area = frame.area();

            //This is a paragraph widget (simple text) and I will dynamically format it to show the counter
            //In Rust, a name ending in !, is a Macro. Macros can take a variable number of arguments.
            //Functions, on the other hand, expect a fixed number of arguments
            let text = Paragraph::new(format!(
                "Welcome to the beginner dashbord! \n\n\
                    Counter: {} \n\n\
                    Press 'left'/'right' to change the count. \n\
                    Press 'q' to quit",
                counter
            ))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Main Window "),
            ); //Add a border

            frame.render_widget(text, area);
        })?;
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
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') => break,    //exit the loop if i press q
                        KeyCode::Left => counter -= 1,  // decrement by one
                        KeyCode::Right => counter += 1, // increment by one
                        _ => {}                         //Ignore other keys
                    }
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
