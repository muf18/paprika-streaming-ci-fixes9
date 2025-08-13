fn main() {
    let candidate = std::path::Path::new("proto/stream.proto");
    if !candidate.exists() {
        panic!("stream.proto not found at {}", candidate.display());
    }
    prost_build::Config::new()
        .compile_protos(&[candidate], &["proto"]).unwrap();
}
