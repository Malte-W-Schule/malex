
//todo split Diretion for (Up Dow) (left right)? both with "Option".. or Not"
// example: updown: up ; leftright: none = only up?

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction{
    Up,
    UpperRight,
    Right,
    DownRight,
    Down,
    DownLeft,
    Left,
    UpperLeft,
}