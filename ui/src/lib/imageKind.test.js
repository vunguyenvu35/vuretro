import test from 'node:test';
import assert from 'node:assert/strict';
import { imageKind, isPixelated } from './imageKind.js';

test('UI-09-R73: box art, tall 0.7 and wide 1.4, is box art (smooth, never pixelated)', () => {
  assert.equal(imageKind(490, 700), 'boxart');
  assert.equal(imageKind(980, 700), 'boxart');
  assert.equal(imageKind(700, 1000), 'boxart');
});

test('UI-09-R73: a 4:3 screenshot is a screenshot (pixelated when upscaled)', () => {
  assert.equal(imageKind(320, 240), 'screenshot');
  assert.equal(imageKind(640, 480), 'screenshot');
  assert.equal(imageKind(256, 224), 'screenshot');
  assert.equal(imageKind(256, 240), 'screenshot');
  assert.equal(imageKind(240, 160), 'screenshot', 'a GBA frame');
});

test('UI-09-R73: a portrait arcade frame is portrait (contained, never stretched, pixelated)', () => {
  assert.equal(imageKind(240, 320), 'portrait');
  assert.equal(imageKind(224, 288), 'portrait');
  assert.equal(imageKind(288, 384), 'portrait');
});

test('UI-09-R73: a small handheld frame is tiny', () => {
  assert.equal(imageKind(160, 144), 'tiny');
  assert.equal(imageKind(160, 102), 'tiny');
  assert.equal(imageKind(160, 152), 'tiny');
  assert.equal(imageKind(199, 199), 'tiny');
  assert.equal(imageKind(200, 200), 'screenshot');
});

test('imageKind: the 640 px line between screenshots and box art, and unusable sizes', () => {
  assert.equal(imageKind(640, 480), 'screenshot');
  assert.equal(imageKind(641, 481), 'boxart');
  for (const bad of [[0, 0], [NaN, 10], [10, undefined], [-5, 5], [null, null]]) assert.equal(imageKind(...bad), 'boxart', `unknown size ${bad}: smooth, the safe choice`);
});

test('isPixelated: only the low-resolution kinds are scaled with nearest-neighbour', () => {
  assert.deepEqual(['boxart', 'screenshot', 'portrait', 'tiny'].map(isPixelated), [false, true, true, true]);
  assert.equal(isPixelated('anything else'), false);
});
