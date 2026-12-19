use std::path::PathBuf;

use clap::{Parser, ValueEnum};

#[derive(Parser)]
struct Args {
    /// Directory of the `image` to be flashed
    #[arg(long, short)]
    image: PathBuf,

    /// Directory of the `device` to be flashed
    #[arg(long, short)]
    device: PathBuf,

    /// Name that will be assigned to the `device` after flashing it
    #[arg(long, short)]
    label: Option<String>,

    /// Partition Scheme to used at flashing
    /// GPT for modern UEFI (non-CSM) systems
    /// MBR for legacy BIOS or UEFI (CSM) systems
    #[arg(long, short, default_value_t, value_enum)]
    partition: PartitionScheme,

    /// Filesystem format that the `device` will be flashed to
    #[arg(long, short, default_value_t, value_enum)]
    format: FilesystemFormat,

    /// Kind of `image` that will be flashed
    #[arg(long, short, default_value_t, value_enum)]
    kind: ImageKind,
}

// TODO: Replace with the real library API wrapped in a new type.
#[derive(ValueEnum, Clone, Copy, Debug, Default)]
enum PartitionScheme {
    #[default]
    Gpt,
    Mbr,
}

// TODO: Replace with the real library API wrapped in a new type.
#[derive(ValueEnum, Clone, Copy, Debug, Default)]
enum FilesystemFormat {
    #[default]
    Fat32,
    Ntfs,
    ExFat,
    Ext4,
}

// TODO: Replace with the real library API wrapped in a new type.
// Also to be discussed, since these kinds are based off of Lufus old API,
// not real ISO kinds.
#[derive(ValueEnum, Clone, Copy, Debug, Default)]
enum ImageKind {
    #[default]
    Linux,
    Windows,
    Other,
    FormatOnly,
}

fn main() {
    let args = Args::parse();

    println!("{}", args.image.display());
    println!("{}", args.device.display());
    println!("{:?}", args.label);
    println!("{:?}", args.partition);
    println!("{:?}", args.format);
    println!("{:?}", args.kind);
}
