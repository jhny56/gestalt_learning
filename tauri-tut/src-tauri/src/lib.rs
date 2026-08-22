// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use std::sync::Mutex;
use tauri::{AppHandle, Emitter}; // this is used to emit events from the backend to the frontend, so that the frontend can listen to these events and update the UI accordingly

#[derive(serde::Serialize, serde::Deserialize)]
struct User {
    name: String,
    age: u32,
}
 
#[tauri::command]  // when this is called from the frontend, it will return a greeting message with the user's name and age
fn greet(state : tauri::State<Mutex<User>>) -> String {

    let user: &User = &*state.lock().unwrap(); // this locks the mutex and gets the user state in Rust
    user.clone();

    format!(
        "Hello, {}! You are {} years old. You've been greeted from Rust!",
        user.name, user.age
    )
}

#[tauri::command]  // when this is called from the frontend, it will set the user state in Rust
fn set_user(
    app: AppHandle,
    state: tauri::State<Mutex<User>>,
    user: User,
) -> bool {
   
    *state.lock().unwrap() = User { name: user.name.clone(), age: user.age };  // this locks the mutex and sets the user state in Rust
                                                                               // user.name is a string so we need to clone it, 
                                    // because we are moving the ownership of the string to the new User struct, and we want to keep the original string in the frontend
    // This is equivalent to:

    // let mut guard = state.lock().unwrap();
    // *guard = User {
    //     name: user.name,
    //     age: user.age
    // };

    app.emit("user-updated", &user).unwrap(); // this emits an event to the frontend with the updated user state, so that the frontend can listen to this event and update the UI accordingly
                                              // the & is used to Give emit() a reference to user, but don't give it ownership.  
    true
}


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Mutex::new(User { name: String::from(""), age: 0 }))  // this creates a new Mutex<User> and manages it in the Tauri application state, its global
                                                                      // so if both the react and rust needs it, then better to save it in the state, so that both can access it  
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, set_user])  // Register the `greet` command so it can be called from the frontend
        .run(tauri::generate_context!())
        .expect("error while running tauri application");   
}