use cmake::Config;

fn main() {

    // Specify the header file for your C++ library
    let header_file = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap())
        .join("../cpp-holder/include/holder.h")
        .to_str()
        .expect("Failed to convert header path to string")
        .to_owned();

    // Output directory for generated bindings
    let bindings_output = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("bindings.rs");

    let bindings = bindgen::Builder::default()
        .header(header_file) // Path to the header file
        .clang_arg("-xc++")                    // Treat as C++ code
        .clang_arg("-std=c++17")               // Use C++17 standard
        .allowlist_function(".*")             // Generate all function bindings
        .allowlist_type(".*")                 // Generate all type bindings
        .allowlist_var(".*")                  // Generate all variable bindings
        .derive_default(true)                 // Generate Default trait implementations
        .derive_debug(true)                   // Generate Debug trait implementations
        .derive_copy(true)                    // Generate Copy trait implementations
        .generate()
        .expect("Unable to generate bindings");


    // Write the generated bindings to the output file
    bindings
        .write_to_file(bindings_output)
        .expect("Couldn't write bindings!");



    let project_root = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is not set");
    let cpp_lib_dir = format!("{}/../cpp-holder", project_root);

    println!("cargo:rerun-if-changed={cpp_lib_dir}");

    let dst = Config::new(cpp_lib_dir)
        .define("CMAKE_BUILD_TYPE", "Release")
        .build_target("cpp-holder")
        .build();


    println!("cargo:rustc-link-search=native={}/build", dst.to_str().unwrap());

    println!("cargo:rustc-link-lib=static=cpp-holder");
    println!("cargo:rustc-link-lib=stdc++");
}