use iced::widget::{Column, Row, checkbox, container, row, text};
use iced::{Element, Length};
use serde::{Deserialize, Serialize};
use std::{fs, io};

#[derive(Serialize, Deserialize)]
struct Book {
    id: u64,
    title: String,
    author: String,
    is_read: bool,
}

/// Stores the books in the library.
struct PluteoApp {
    books: Vec<Book>,
    load_error: Option<String>,
}

// No user actions are supported yet.
#[derive(Debug, Clone)]
enum Message {}

fn update(_state: &mut PluteoApp, message: Message) {
    match message {}
}

fn view(state: &PluteoApp) -> Element<'_, Message> {
    let mut context: Column<Message> = Column::new();
    if let Some(warning) = &state.load_error {
        let line = format!("Aviso: {warning}");
        let message = row![text(line),];
        context = context.push(message);
    }
    let header: Row<Message> = row![
        text("Title").width(Length::FillPortion(3)),
        text("Author").width(Length::FillPortion(2)),
        text("Reading Status").width(Length::FillPortion(2)),
    ]
    .width(Length::Fill)
    .spacing(12);
    context = context.push(header);

    let spacing: Row<Message> = row![].width(Length::Fill).height(12);
    context = context.push(spacing);
    for book in &state.books {
        let reading_status: &str = if book.is_read { "Read" } else { "Unread" };
        let row: Row<Message> = row![
            text(book.title.as_str()).width(Length::FillPortion(3)),
            text(book.author.as_str()).width(Length::FillPortion(2)),
            checkbox(book.is_read)
                .label(reading_status)
                .width(Length::FillPortion(2)),
        ]
        .width(Length::Fill)
        .spacing(12);
        context = context.push(row);
    }

    container(context).padding(8).into()
}

fn load_books(path: &str) -> Result<Vec<Book>, String> {
    let book_list = match fs::read_to_string(path) {
        Ok(book_list) => book_list,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.to_string()),
    };
    serde_json::from_str(&book_list).map_err(|error| error.to_string())
}

fn initial_state() -> PluteoApp {
    match load_books("./biblioteca.json") {
        Ok(books) => {
            let load_error = None;
            PluteoApp { books, load_error }
        }
        Err(error) => {
            let load_error = Some(error);
            let books = Vec::new();
            PluteoApp { books, load_error }
        }
    }
}

fn main() -> iced::Result {
    iced::application(initial_state, update, view)
        .title("Plúteo")
        .window_size((400.0, 300.0))
        .run()
}
