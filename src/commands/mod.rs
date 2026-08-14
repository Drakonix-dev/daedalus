use crate::cli::{RunArgs, ServeArgs};

pub(crate) fn run(args: RunArgs) {
    println!("args: {:?}", args)
}

pub(crate) fn serve(args: ServeArgs) {
    println!("args: {:?}", args)
}
