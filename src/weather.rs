use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use std::fs::File;
//Represents the actual file on my drive. I am uing it to open/create files

use std::io::BufReader;
//"BufReader" stands for 'Buffered Reader'. Instead of reading a file one byte at a time (which is slow)
//this helper grabs a huge chunk of the file into memory(buffer) so reading it is super fast

use std::path::Path;
//It is a safe way to talk about file locations(e.g., C:\User... vs /home/user...) so that my code
//works on Windows, Linux and Mac without breaking.

//Importing my data structure
use crate::data::WeatherData;

//Defining the filename in my cache (I'll save the data here)
const CACHE_FILE: &str = "weather.json";

/*UI Function: main.rs calls it
 * This function is "pub" so that main.rs can see it
 * It takes 'data' as an argument because main.rs owns the data
 * */
pub fn draw(frame: &mut Frame, area: Rect, data: &WeatherData) {
    //choosing color based on online/offline status
    let status_color = if data.is_offline {
        Color::Red
    } else {
        Color::Cyan
    };

    //Formating the test string
    //{:.1} rounds the temperature to 1 decimal place
    let text = format!(
        "Brasilia: {:.1}°C\nCondition: {}\nUpdated: {}",
        data.temperature, data.status, data.last_updated
    );

    //Dwaring the widget
    let widget = Paragraph::new(text)
        .block(Block::new().borders(Borders::ALL).title(" Weather "))
        .style(Style::default().fg(status_color)) // Applying the conditional color
        .alignment(Alignment::Center);

    frame.render_widget(widget, area);
}

/*in many languages like java and python, without a try-catch-finally block
 * But rust refuses to crash.
 * 'File::create' returns a 'Result'. It is basically a package that contains either:
 * 1. Ok(file): "Success, here is the file path/handle"
 * 2. Err(error): "Failure. here is why it failed"
 * The "match" block forces me to handle both posibilities safely
 * */

//Function to sava data to file (writer)
//This will be called when we successfullf fetch new data from the internet
pub fn save_cache(data: &WeatherData) {
    //'File::create' opens a file for writing
    //If a file doesn't exist, it will create it.
    //If it does, it will overwrite it
    match File::create(CACHE_FILE) {
        Ok(file) => {
            //a
            //'serde_json::to_writer' does the heavy lifting
            //It taked my rust struct (data) and converts it into JSON text inside the file
            if let Err(e) = serde_json::to_writer(file, data) {
                //b
                eprintln!("Failed to save weather cache: {}", e); //c
            }
        }
        Err(e) => eprintln!("Failed to create cache file: {}", e),
    }
}
//future ref: trying to understand what i wrote:
//a. Unwrapping: Ok(file) is pattern matching.
//      - If the results is a success (Ok), it will take the 'file'  object `inside` the success package and let me use it in this block
//b. Writing: to_writer(file, data) asks the library to write 'data' into the 'file'
//b. 'if let Err(e)' does: Run the write command, I only care if it fails. If it returns an 'Err',
//      catch the message, name it 'e' and run the code inside braces
//c. 'e' is the variable holding the actual error details.

//function to load data (reader)
//This function will be called ONCE when the app starts up.
//It returns 'Option<>WeatherData':
// - Some(data): We found a file and loaded it succcessfully
// - None: No file exists(on the first run) OR the file was corrupted
pub fn load_cache() -> Option<WeatherData> {
    //This function has 2 steps:
    //1: Checking if the file exists before opening it
    if !Path::new(CACHE_FILE).exists() {
        return None;
    }

    //2: trying to open the file
    match File::open(CACHE_FILE) {
        Ok(file) => {
            //BufReader makes reading faster by reading big chunks at a time.
            let reader = BufReader::new(file);

            //Parsing the JSON
            //'serde_json::from_reader' reads the text and tries to fit it in my 'WeatherData' struct fields
            match serde_json::from_reader(reader) {
                Ok(data) => Some(data), //Success!
                Err(_) => None,
            }
        }
        Err(_) => None, //Could not open the file (maybe permission error?)
    }
}
