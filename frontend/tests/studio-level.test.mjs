// Phase 21 (2026-12-10): what each interface level sends from "Nowa lekcja" (src/lib/studio-level.ts).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { atLeast, methodSetting, visibleDraft } from '../src/lib/studio-level.ts';

// A draft with every field changed from its default, as left behind by the advanced view.
const full = () => ({
	class_id: 'c1',
	topic: 'Kampania reklamowa',
	start_mode: 'with_students',
	knowledge_level: 'apply',
	sources_mode: 'only_mine',
	source_ids: ['s1'],
	check_type: 'kartkowka',
	exercise_types: ['essay'],
	culture: true,
	difficulty: 'advanced',
	method: 'case_study',
	own_method: '',
	notes: 'bez telefonów'
});

test('levels are ordered simple < standard < advanced', () => {
	assert.ok(atLeast('advanced', 'standard'));
	assert.ok(atLeast('standard', 'standard'));
	assert.ok(!atLeast('simple', 'standard'));
});

test('simple keeps only the pilot teacher\'s fields; hidden ones go back to defaults', () => {
	const d = visibleDraft(full(), 'simple');
	assert.equal(d.start_mode, 'options');
	assert.equal(d.knowledge_level, 'new');
	assert.equal(d.sources_mode, 'suggest');
	assert.deepEqual(d.source_ids, []);
	assert.equal(d.check_type, 'auto');
	assert.deepEqual(d.exercise_types, []);
	// Phase 27: references to culture, ticked in a fuller view, do not steer a simple lesson.
	assert.equal(d.culture, false);
	// What simple shows stays as chosen.
	assert.equal(d.difficulty, 'advanced');
	assert.equal(d.method, 'case_study');
	assert.equal(d.notes, 'bez telefonów');
});

test('a simple-level revision lesson tells the assistant the class is revising', () => {
	assert.equal(visibleDraft({ ...full(), method: 'revision' }, 'simple').knowledge_level, 'revise');
	// From standard on the teacher's own choice of stage wins.
	assert.equal(visibleDraft({ ...full(), method: 'revision' }, 'standard').knowledge_level, 'apply');
	// Phase 24 A: revision is the stage, never sent as a method.
	assert.equal(methodSetting('revision', ''), undefined);
});

test('standard adds sources, stage, start and check; advanced also the exercise types', () => {
	const s = visibleDraft(full(), 'standard');
	assert.equal(s.start_mode, 'with_students');
	assert.deepEqual(s.source_ids, ['s1']);
	assert.equal(s.check_type, 'kartkowka');
	assert.deepEqual(s.exercise_types, []);
	assert.deepEqual(visibleDraft(full(), 'advanced'), full());
});

test('the method is a code, the teacher\'s own words, or left to the assistant', () => {
	assert.equal(methodSetting('workshop', ''), 'workshop');
	// Phase 24 A: a former lesson form is a method from the one list.
	assert.equal(methodSetting('flipped', ''), 'flipped');
	assert.equal(methodSetting('own', '  metoda stacji  '), 'metoda stacji');
	assert.equal(methodSetting('own', '   '), undefined);
	assert.equal(methodSetting('auto', 'x'), undefined);
});
