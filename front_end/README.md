# Spreadsheet GUI Project

This project is a spreadsheet application built using Rust and the Leptos framework. It provides a user-friendly interface for managing and interacting with spreadsheet data.

## Project Structure

The project is organized as follows:

```
spreadsheet
├── src
│   ├── app.rs                # Main application logic and rendering loop
│   ├── components            # UI components for the spreadsheet
│   │   ├── mod.rs            # Module for exporting components
│   │   ├── cell.rs           # Cell component representing individual cells
│   │   ├── grid.rs           # Grid component managing the spreadsheet layout
│   │   └── toolbar.rs        # Toolbar component for UI controls
│   ├── main.rs               # Entry point of the application
│   └── models                # Data models for the application
│       └── mod.rs            # Module for exporting data models
├── Cargo.toml                # Rust project configuration and dependencies
├── index.html                # Main HTML file for the application
├── style.css                 # Styles for the application UI
└── README.md                 # Project documentation
```

## Getting Started

To get started with the project, follow these steps:

1. **Install Rust**: Ensure you have Rust installed on your machine. You can install it using [rustup](https://rustup.rs/).

2. **Set Up the Project**: Create the directory structure as shown above.

3. **Add Dependencies**: Open the `Cargo.toml` file and add Leptos as a dependency, along with any other libraries you may need for your spreadsheet module.

4. **Install a Web Server**: To serve your `index.html` file, you can use a web server like `trunk` or `wasm-pack`. Install one of these tools to facilitate serving your application.

5. **Choose a Code Editor**: Use a code editor or IDE of your choice, such as Visual Studio Code, to work on your project.

## Usage

Once you have set up the project and installed the necessary tools, you can start developing your GUI application using Leptos. Refer to the individual component files for implementation details and how to integrate them into the main application logic.

## Contributing

Feel free to contribute to this project by submitting issues or pull requests. Your feedback and contributions are welcome!