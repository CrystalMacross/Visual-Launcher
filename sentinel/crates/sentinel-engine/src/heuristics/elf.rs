//! Heuristik für Linux-Programme (ELF).

use goblin::elf::Elf;
use goblin::elf::program_header::{PF_W, PF_X, PT_LOAD};

use super::Finding;
use crate::types::Category;

pub fn analyze(data: &[u8], out: &mut Vec<Finding>) {
    let head = &data[..data.len().min(8192)];
    if head.windows(4).any(|w| w == b"UPX!") {
        out.push(Finding::new("elf.packer", 20, "Mit UPX gepackt", Some(Category::Packed)));
    }
    if let Ok(elf) = Elf::parse(data) {
        let rwx = elf.program_headers.iter().filter(|p| p.p_type == PT_LOAD && p.p_flags & PF_X != 0 && p.p_flags & PF_W != 0).count();
        if rwx > 0 {
            out.push(Finding::new("elf.segment_rwx", 10, "Ladbares Segment ist gleichzeitig beschreibbar und ausführbar", None));
        }
        if elf.section_headers.is_empty() && data.len() > 16 * 1024 {
            out.push(Finding::new("elf.no_sections", 10, "Keine Abschnittstabelle (typisch für gepackte oder manipulierte Programme)", None));
        }
    }
}
