# Current gaps and requirement traceability

Purpose: identify work still needed after the observed reference-style/Summary/tools implementation.
Update when: an accepted task or owner decision changes gaps; canonical task state remains TASKS.json.

Assessment baseline: fd11b91 on 2026-12-29, including the integrated corrective plan. Source and historical native captures were reviewed; no fresh native/provider walkthrough. CURRENT_STATE owns capability inventory; REPOSITORY_ANALYSIS owns source findings and limitations. Prior capture-time inventories remain in Git/history and dated analysis sections.

| Gap / observation | Existing requirements | Disposition / owners |
| --- | --- | --- |
| Complete Windows screen/state/flow prototype and explicit owner design approval are absent (RA-027) | New NFR-022; NFR-006/021 and all active MVP FRs | New TODO JWD-139..150; PROTOTYPE_PLAN owns inventory. All 43 old TODOs now depend on JWD-150; no completed task is reopened |
| Modal editing refocuses Close on state updates (RA-020) | NFR-006/021; FR-005/007/008/011 | New TODO JWD-132, consumed by palette JWD-042 and native JWD-045 |
| Current date/zone defaults, reporting handoff, maintenance source instants and readable timestamps need correction (RA-021) | FR-004/013/014/015/019; NFR-001/006 | New TODO JWD-133; JWD-043 still owns durable preferences |
| Dirty issue notes can be lost on context replacement (RA-022) | FR-017; NFR-006/013 | New TODO JWD-134; Save/Discard/Cancel and async context tests |
| Issue keyboard access, inspector drawer and unnamed actions need correction (RA-023) | FR-002/003/018; NFR-006/021 | New TODO JWD-135; shared focus mechanism and behavioral/native tests |
| Some copied normal-text color pairings fail contrast (RA-024) | NFR-006/021 | New TODO JWD-136; preserve palette identity with accessible semantic pairings |
| Floating timer oversized (RA-025) | FR-011/012; NFR-001/002/006/021 | New TODO JWD-137; STYLE_GUIDE compact working targets, native content/bounds and scaling verification |
| Today/templates/main timer need a clearer primary workflow (RA-026) | FR-004/011/018; NFR-006/021 | New TODO JWD-138; on-demand management/contextual secondary controls |
| Palette, durable preferences, disconnect/erase and user-facing encrypted recovery remain pending | FR-017..020, FR-031..033/043 | Existing JWD-042..046 and JWD-070..072; consume corrective primitives without bypassing their gates |
| Release/security/license/upgrade/install and later platforms need their actual evidence | NFR-007..012/019/020 and later requirements | Existing release/expansion plan; JWD-045/046 and release JWD-050 consolidate new UI regressions |

Reference styling, Summary/export and notes/templates/recents are implemented, rather than absent features. Every existing status and completed task object is preserved; corrective tasks do not revoke prior acceptance. This authorized plan changes no application, dependency, native permissions, historical evidence or release policy. Structural planning verification is separate from future native corrective acceptance.

Prototype approval and implementation-delta alignment precede every pending development task, including the corrective owners above. This plan inventories 54 review surfaces and creates no HTML artifact; final native acceptance remains separate.
