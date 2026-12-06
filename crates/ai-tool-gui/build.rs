fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/ai-tool.ico");
        if let Err(error) = res.compile() {
            eprintln!("failed to embed the application icon: {error}");
        }
    }
}
