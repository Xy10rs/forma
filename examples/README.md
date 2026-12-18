# Forma studio examples

> **AI assistance disclosure:** Forma's own code, documentation, example designs and release materials were written with the help of artificial intelligence (AI).

Open `daybook.json` for English labels or `daybook.ru.json` for Russian labels in Forma 1.3 or later. These format-7 projects contain editable screen design, event rules, data bindings, a reusable component and a small logic chain. They contain no Python or Rust code blocks.

Daybook has Dashboard and Settings screens. Add/edit/complete/filter tasks, keep notes, change the profile and daily target, and show or hide the notes panel. The target summary demonstrates Read variable → Format text → Text in Logic. Inputs and buttons use the same objects in Design and in the running preview.

Press F5 to test, F8 to inspect behavior, and F4 to check the design. Choose a different workspace to explore the hierarchy, logic, data definitions and component snapshot. See [the Studio guide](../docs/STUDIO.md) or [русское руководство](../docs/STUDIO.ru.md).

The initial sample tasks and settings are part of the design. Accepted runtime changes are stored separately under the project's data identity. Preview and exported applications have separate namespaces. Save as retains that identity; it does not create an independent data store. The English and Russian examples have different identities.
