fn main() -> Result<(), Box<dyn std::error::Error>> {
    let protoc_path = protoc_bin_vendored::protoc_bin_path().expect("vendored protoc");
    std::env::set_var("PROTOC", protoc_path);
    tonic_build::compile_protos("proto/historic_data.proto")?;
    Ok(())
}
