use clap::{Parser, ValueEnum};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "pdfs", version, about = "Terminal PDF Viewer")]
pub struct Cli {
    // pdf file
    pub file: Option<PathBuf>,
    
    // start page
    #[arg(long)] pub page: Option<usize>,

    // zoom percent
    #[arg(long)] pub zoom: Option<f32>,
    #[arg(long, value_enum)] pub fit: Option<Fit>,
    #[arg(long)] pub continuous: bool,
    #[arg(long)] pub dark: bool,
    #[arg(long)] pub cache: Option<usize>,
    #[arg(long, value_enum)] pub backend: Option<Backend>,
    #[arg(long)] pub text: bool,
    #[arg(long)] pub debug: bool,
    #[arg(long)] pub analyze: bool,
    #[arg(long)] pub list_backends: bool,
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fit {
    Page,
    #[default] Width,
    Manual
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    #[default] Auto,
    Kitty,
    Sixel,
    Iterm2,
    Halfblocks,
    Text
}
