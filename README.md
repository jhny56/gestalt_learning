# gestalt_learning
learn projects


npm create tauri-app@latest

✔ Project name · tauri-tut
✔ Identifier · com.user.tauri-tut
✔ Choose which language to use for your frontend · TypeScript / JavaScript - (pnpm, yarn, npm, deno, bun)
✔ Choose your package manager · npm
✔ Choose your UI template · React - (https://react.dev/)
✔ Choose your UI flavor · TypeScript

Then cd to the project and 
npm install
npm run tauri dev

I added this in tauri.conf.json:
"withGlobalTauri": true,  // This is required for the Tauri API to be available in the frontend


Ownership = who is responsible for the value.
Borrowing = temporarily using someone else's value without taking responsibility for it.

let user1 = User {
    name: "Johnny".to_string(),
    age: 25,
};
let user2 = user1; <---------- This moves ownership of data from user1 to user2, so you can no longer use user1.
let user2 = &user1; <--------- This transfer ownership (borrowing), so user2 can temporarly access the data, but not own it.