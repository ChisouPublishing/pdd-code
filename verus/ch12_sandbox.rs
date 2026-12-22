// Chapter 12 — Guardrails for an AI agent's tools.
// 第12章 — AI エージェントの操作ガードレール。
//
// Paths are modelled as sequences of components. Turning a real OS path
// into components, symbolic links and the file system itself are Trusted
// (trusted/src/fs_guard.rs canonicalizes and is tested). What is Proven
// here is the logic: no input — however many `..` — resolves outside root.
use vstd::prelude::*;

verus! {

// region: path_model
#[derive(Clone, Copy)]
pub enum Comp {
    Name(u64),  // an interned file or directory name
    Cur,        // "."
    Parent,     // ".."
}

pub open spec fn is_name(c: Comp) -> bool {
    match c {
        Comp::Name(_) => true,
        _ => false,
    }
}

pub open spec fn all_names(s: Seq<Comp>) -> bool {
    forall|i: int| 0 <= i < s.len() ==> is_name(#[trigger] s[i])
}

pub open spec fn under_root(p: Seq<Comp>, root: Seq<Comp>) -> bool {
    p.len() >= root.len() && p.subrange(0, root.len() as int) == root
}
// endregion: path_model

// region: resolve
pub fn resolve(root: &Vec<Comp>, input: &Vec<Comp>) -> (r: Option<Vec<Comp>>)
    requires
        all_names(root@),
    ensures
        match r {
            Some(p) => under_root(p@, root@) && all_names(p@),
            None => true,
        },
{
    let mut out: Vec<Comp> = Vec::new();
    let mut i: usize = 0;
    while i < root.len()
        invariant
            i <= root.len(),
            all_names(root@),
            out@ =~= root@.subrange(0, i as int),
        decreases root.len() - i,
    {
        out.push(root[i]);
        i = i + 1;
        proof {
            assert(out@ =~= root@.subrange(0, i as int));
        }
    }
    proof {
        assert(out@ =~= root@);
    }
    let mut j: usize = 0;
    while j < input.len()
        invariant
            j <= input.len(),
            out@.len() >= root@.len(),
            out@.subrange(0, root@.len() as int) =~= root@,
            all_names(out@),
        decreases input.len() - j,
    {
        let c = input[j];
        match c {
            Comp::Name(_) => {
                out.push(c);
                proof {
                    assert(out@.subrange(0, root@.len() as int) =~= root@);
                    assert(all_names(out@));
                }
            },
            Comp::Cur => {},
            Comp::Parent => {
                if out.len() > root.len() {
                    let _ = out.pop();
                    proof {
                        assert(out@.subrange(0, root@.len() as int) =~= root@);
                        assert(all_names(out@));
                    }
                } else {
                    // ".." at the root would escape: refuse.
                    return None;
                }
            },
        }
        j = j + 1;
    }
    Some(out)
}
// endregion: resolve

// region: allowlist
// Commands are interned ids. Only ids in the allowlist may run.
pub fn is_allowed(allow: &Vec<u32>, cmd: u32) -> (ok: bool)
    ensures
        ok <==> allow@.contains(cmd),
{
    let mut i: usize = 0;
    while i < allow.len()
        invariant
            i <= allow.len(),
            forall|k: int| 0 <= k < i ==> allow@[k] != cmd,
        decreases allow.len() - i,
    {
        if allow[i] == cmd {
            proof {
                assert(allow@[i as int] == cmd);
            }
            return true;
        }
        i = i + 1;
    }
    false
}
// endregion: allowlist

// region: privilege
// A non-root agent can never obtain uid 0 through this gate.
pub fn may_switch_user(current_uid: u32, target_uid: u32) -> (ok: bool)
    ensures
        current_uid != 0 && target_uid == 0 ==> !ok,
        ok ==> target_uid == current_uid || current_uid == 0,
{
    current_uid == 0 || target_uid == current_uid
}
// endregion: privilege

} // verus!
