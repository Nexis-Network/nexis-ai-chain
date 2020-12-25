use codec::Decode;
use structopt::StructOpt;

// use nexis_types;

#[derive(Debug, StructOpt)]
#[structopt(name = "Nexis Debug Utility CLI")]
enum Cli {
    DecodeWorkerMessage {
        #[structopt(short)]
        hex_data: String,
    }
}

fn main() {
    let cli = Cli::from_args();
    match cli {
        Cli::DecodeWorkerMessage { hex_data } => {
            let data = hex::decode(hex_data)
                .expect("Failed to parse hex_data");
             let msg: nexis_types::SignedWorkerMessage = Decode::decode(&mut data.as_slice())
                .expect("Failed to decode message");
            println!("Decoded: {:?}", msg);
        }
    }
}
