// I am creating a structures that will hold my Weather and Currency data
//

/*Note:
 * 1. What is 'pub'? It stands for public. By default, everything is Private(Hidden)
 *      If we do not write pub, only the file inside the specific file can see it.
 *      Since main.rs needs to see my 'WeatherData' struct,I must make it pub
 *
 * 2. What is # ? It is Attribute.
 *
 * 3. Why #[derive(...)] on top of every struct? Apparently, it is one of Rust's features
 *      - Instead of writing code to convert my struct to JSON manually,, #[derive(Serialize)] tells Rust to write the code for me automatically
 *      - i put it on top of every struct as i want every struct to be saveable/printable.
*/
use serde::{Deserialize, Serialize};

/* This file acts as a "single source of truth" for my entire appliation.
 * Instead of havinf variables scattered everywhere, I will keep them all here
*/

#[derive(Clone)]
pub struct AppState {
    pub weather: WeatherData,
    pub currency: CurrencyData,
}
//This allows me to make a copy of the state easily.
//When I send data from the backend thread to the UI thread, I am actually sendiing a *clone* (a copy) of the data

impl AppState {
    //A constructor to create a blank state when the app first launches.
    pub fn new() -> Self {
        //This Self is the Return Type. It’s a shortcut for "The name of the struct we are currently inside."
        //If I am in impl AppState, Self means AppState. It tells the caller that It promises to return an AppState.
        Self {
            //This Self is the Constructor. It’s saying "Okay, create the actual object now."
            //::default() is a very common practice in RUST to load default values
            weather: WeatherData::default(),
            currency: CurrencyData::default(),
        }
    }
}

//below for #[derive(Serialize, Deserialize, Clone, Debug)], these are the words in 'serde' crate
// - Serialise: This turns struct to text (JSON) so that i can save it to a file
// - Deserialise: This turns JSON back to struct
// - Debug: allows me to print the struct to the console for debugging
// - Clone: allows me to clone the data

// Weather Data Structure
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WeatherData {
    pub temperature: f64,     //storing numetic temperature (25.5)
    pub status: String,       //Text description (Rainy, cloudy, clear)
    pub last_updated: String, //Timestamp of when i last fetched the data
    pub is_offline: bool,     //A flag to tell the UI that i am using an old cached data
}

// 'Default' allows me to create a "blank" version of struct without typing every field manually.

impl Default for WeatherData {
    fn default() -> Self {
        Self {
            temperature: 0.0,
            status: "Loading...".to_string(),
            last_updated: "Never".to_string(),
            is_offline: true,
        }
    }
}

// Currency Data Structure
// Similar to WeatherData, but for money

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CurrencyData {
    pub usd_rate: f64, //how much is 1 usd worth in BRL
    pub last_updated: String,
}

impl Default for CurrencyData {
    fn default() -> Self {
        Self {
            usd_rate: 5.0, // A safe fallback value if nothing is found
            last_updated: "Never".to_string(),
        }
    }
}
