#[derive(Debug, Clone, Copy, PartialEq, Eq)] // <- hiermit kann das Zustände kopieren, vergleichen, etc.
pub enum ScreenState{ // Um zu checken in welchem wo man im Game gerade ist, maybe besseren Namen einfallen lassen?
    Titlescreen,
    MainMenu,
    Settings,
    Playing
}

impl ScreenState{
    //todo: Funktionen die für Zustände benutzt werden hierhin verlagern??
    // input_manager und screenstate bisl das "gleiche" , handeln intput zu verschiedenen zeitpunken,
    // mby screenstate nich als eigenes sctrut und über input_manager...
}