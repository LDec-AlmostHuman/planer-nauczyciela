import type { Messages } from "../types";

export const classes: Messages["classes"] = {
  newTitle: "New class",
  editTitle: "Edit class",
  newButton: "New class",
  infoTitle: "Class details",
  name: "Class name (e.g. 4TR)",
  subject: "Subject",
  schoolType: "School type",
  studyForm: "Form of study",
  grade: "Grade (year of study)",
  profile: "Profile or track",
  qualification: "Vocational qualification",
  voivodeship: "Voivodeship",
  schoolYear: "School year",
  cohort: "Start of studies",
  graduating: "Graduating class (final exams)",
  choose: "choose…",
  // Phase 20 (the pilot teacher, 2026-11-18): voivodeship with the breaks, named empty fields, a way back.
  voivodeshipHint: "Decides the winter holiday dates.",
  profilePlaceholder: "e.g. advertising technician (optional)",
  subjectPlaceholder: "e.g. Advertising campaigns, mathematics",
  lessonLength: "Lesson length",
  lessonOwn: "other",
  lessonOwnLabel: "Lesson length in minutes",
  errLessonLength: "Lesson length: 10 to 180 minutes.",
  more: "More about the class (optional): name, school year, timetable, winter holidays",
  moreTitle: "Other class details",
  subjectArea: "Subject in the core curriculum",
  subjectAreaHint:
    "The assistant picks the core-curriculum requirements by it. It is set for you as you type the subject.",
  // Phase 25 stage 3b.
  // Phase 25 B7.
  specialPrimaryHint:
    'Primary school for pupils with a moderate or severe intellectual disability. As the subject, type the name of the classes, e.g. "Social education" - with any other name the assistant uses the whole core curriculum.',
  variant: "Core-curriculum variant",
  variantHint:
    'Each variant has requirements of its own. The extended range (III.1.R) is ticked in the class profile: "Subject taught at the extended level".',
  // Stage 3c: branżowa II has no extended range to point to.
  variantHintPlain: "Each variant has requirements of its own.",
  // Stage 4a: the primary levels; a bilingual class works one level up (2026/378, table 2).
  variantHintSp:
    "Each level has requirements of its own. In a bilingual class pick the level one up.",
  // Stage 3d: the subject select, grouped by whether Planer has the school type's podstawa.
  subjectsWithPodstawa: "With a core curriculum in Planer",
  subjectsOther: "Other subjects",
  voivodeshipNone: "not chosen (no winter holidays)",
  errMissing: "Please fill in: {fields}.",
  backToList: "← Classes",
  detailsSummary: "Class details (school type, school year, teacher…)",
  none: "none",
  ownOption: "other (type in)",
  ownQualification: "Qualification name",
  ownQualificationPlaceholder:
    "code and name of the qualification, e.g. from the core curriculum",
  save: "Save class",
  edit: "Edit",
  delete: "Delete class",
  confirmDelete:
    "Delete class {name} together with its calendar? This cannot be undone.",
  back: "Back to the class data",
  detailsTitle: "Class details",
  teacher: "Teacher",
  yes: "yes",
  no: "no",
  errInvalid: "Fill in all required class fields.",
  errNotFound: "This class was not found.",
  demoRosterTitle: "Students (fictional data - demo)",
  demoRosterNote:
    "This is a showcase class. Real classes do not store any student data.",
  nextYear: "Move to the next school year",
  nextYearTitle: "Move class {name} to the school year {year}?",
  nextYearCopies:
    "The new class gets: your plan and lessons with your changes, the studio lessons with their materials, the class files, the class profile settings and the {year} calendar with the breaks of your voivodeship.",
  nextYearLeaves:
    "Not carried over: the class code and lessons shared with pupils, the number of pupils and their needs, the lesson statuses in the plan (e.g. \"taught\"), your days off (e.g. headteacher's days) and weekend session dates - add them in the new class's calendar.",
  nextYearNewText:
    "In the {year} school year, class {grade} follows the new core curriculum (Dz.U. 2026 item 378). The lessons in the plan move without their assigned requirements: in the new curriculum the same numbers mean other requirements, so you will assign them again. Studio lessons keep the old curriculum's requirements.",
  nextYearEdb:
    "From 2027/2028, class VIII follows the core curriculum of kształcenie obronne in place of edukacja dla bezpieczeństwa (Dz.U. 2026 item 958) - the new class is planned by it.",
  nextYearLevel:
    "Variant: {from} → {to}. You can change it in the new class's details.",
  nextYearOld: "The current class stays as it is.",
  nextYearGo: "Move to {year}",
  nextYearNotice:
    "This class has a new version for the school year {year}. You can archive this one, delete it or keep it.",
  nextYearOpen: "Open the {year} class",
  archive: "Archive",
  keep: "Keep",
  archivedNotice:
    "This class is archived: it is not in the class list or the studio, but you can still open and change it.",
  unarchive: "Restore from the archive",
  archiveSection: "Archive ({n})",
  errMoved: "This class already has a version for the new school year.",
  school: "School",
  schoolPlaceholder: "e.g. Zespół Szkół nr 1 in Kielce",
  schoolHint:
    "Printed on documents in place of the licence name. Useful when you teach in several schools.",
  noSchool: "No school given",
  errBusy:
    "The assistant is still working on this class (the plan or a studio lesson). Wait until it finishes - or load the answer from your chat - and try again.",
  errNextYearUnknown:
    "Planer does not have the next school year's calendar yet. It comes in an update once the ministry publishes it.",
  // Phase 25 B4: "Działy w tym roku".
  dzialyTitle: "Units this year",
  dzialyAll: "all ({n})",
  dzialySome: "chosen: {k} of {n}",
  dzialyHint:
    "The core curriculum covers the whole stage. Tick the units this class covers this school year - the year plan, the requirements map and the studio will use only those. Nothing ticked: every unit. A plan already made does not change; a lesson's requirements can still come from the whole curriculum.",
  dzialySave: "Save units",
  dzialySaved: "Units for this year saved.",
  dzialyEvery: "Tick all",
  dzialyNone: "Clear",
  dzialyInvalid:
    "These units are not in the class's core curriculum. Reload the page and tick them again.",
};
