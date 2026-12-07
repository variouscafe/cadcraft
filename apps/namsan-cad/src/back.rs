//! The back-key chain (SPEC 3.3): what one press of Back does, from the innermost layer out.

/// What is on screen, as far as Back cares.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Layers {
    /// A sheet is open (and not already sliding away).
    pub sheet: bool,
    pub measuring: bool,
    pub selection: bool,
    /// The viewer is showing a drawing (not the start screen).
    pub viewing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Back {
    CloseSheet,
    EndMeasure,
    ClearSelection,
    CloseDrawing,
    /// Nothing is left to close: leave the app.
    Exit,
}

/// One Back press: close the sheet, else end measuring, else clear the selection, else close the
/// drawing, else exit.
pub fn decide(l: Layers) -> Back {
    if l.sheet {
        Back::CloseSheet
    } else if l.measuring {
        Back::EndMeasure
    } else if l.selection {
        Back::ClearSelection
    } else if l.viewing {
        Back::CloseDrawing
    } else {
        Back::Exit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chain_runs_from_the_innermost_layer_out() {
        let mut l = Layers { sheet: true, measuring: true, selection: true, viewing: true };
        let mut seen = Vec::new();
        loop {
            let b = decide(l);
            seen.push(b);
            match b {
                Back::CloseSheet => l.sheet = false,
                Back::EndMeasure => l.measuring = false,
                Back::ClearSelection => l.selection = false,
                Back::CloseDrawing => l.viewing = false,
                Back::Exit => break,
            }
        }
        assert_eq!(seen, [Back::CloseSheet, Back::EndMeasure, Back::ClearSelection, Back::CloseDrawing, Back::Exit]);
    }

    #[test]
    fn the_start_screen_with_a_sheet_closes_the_sheet_first() {
        assert_eq!(decide(Layers { sheet: true, ..Layers::default() }), Back::CloseSheet);
        assert_eq!(decide(Layers::default()), Back::Exit);
    }
}
