fn main() {
    println!("cargo:rerun-if-changed=assets/puquichu.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/puquichu.ico");
        res.set("ProductName", "Puquichu");
        res.set("FileDescription", "Puquichu — Reproductor de música");
        res.compile().expect("Error incrustando el ícono de Windows en Puquichu.exe");
    }
}
