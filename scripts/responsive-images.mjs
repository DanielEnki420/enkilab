// Run from the repository root. Uses Sharp already pinned by Astro's lockfile.
import sharp from 'sharp';
import { createHash } from 'node:crypto';
import { readFile, writeFile, unlink } from 'node:fs/promises';
import { existsSync } from 'node:fs';

const manifestPath = 'src/data/responsive-images.json';
const sources = [
  '/enki.webp', '/projects/decolab.webp', '/projects/ferrum-nova.webp',
  '/projects/dwc.webp', '/projects/soil-coco.webp', '/projects/dns-blocklist-builder.webp',
  '/projects/faktenchecker.webp', '/projects/humanism.webp', '/projects/ai-world-championship.webp',
];
const disk = (url) => `public${url}`;
const targets = (url) => url === '/enki.webp' ? [160, 320] : [320, 640, 768];
const faviconUrl = '/favicon.webp';
const variantUrl = (url, width) => url.replace(/\.webp$/, `-${width}.webp`);
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex');
async function inspect(url) {
  const bytes = await readFile(disk(url));
  const image = sharp(bytes, { failOn: 'warning' });
  const meta = await image.metadata();
  if (meta.format !== 'webp' || !meta.width || !meta.height || (meta.pages ?? 1) !== 1) {
    throw new Error(`Invalid static WebP: ${url}`);
  }
  await image.raw().toBuffer(); // Force full pixel decoding, not just metadata.
  return { url, width: meta.width, height: meta.height, bytes: bytes.length, sha256: sha(bytes) };
}
function srcset(original, variants) {
  return [...variants, original].map((item) => `${item.url} ${item.width}w`).join(', ');
}
function equal(a, b) { return JSON.stringify(a) === JSON.stringify(b); }
async function generate(extend = false) {
  const result = {};
  for (const url of sources) {
    const original = await inspect(url);
    const variants = [];
    for (const width of targets(url)) {
      const target = variantUrl(url, width);
      if (width >= original.width) {
        if (url === '/enki.webp') throw new Error(`Logo original too small for ${width}px`);
        if (existsSync(disk(target))) await unlink(disk(target));
        console.log(`Skip ${target}: would upscale`);
        continue;
      }
      if (extend && existsSync(disk(target))) {
        // The previous manifest was verified before this extension. Keep bytes unchanged.
        variants.push(await inspect(target));
        continue;
      }
      const bytes = await sharp(disk(url), { failOn: 'warning' })
        .resize({ width, withoutEnlargement: true })
        .webp({ quality: url === '/enki.webp' ? 88 : 82, alphaQuality: 100, effort: 6 })
        .toBuffer();
      if (bytes.length >= original.bytes) {
        if (url === '/enki.webp') throw new Error(`Logo variant ${target} does not save bytes`);
        if (existsSync(disk(target))) await unlink(disk(target));
        console.log(`Skip ${target}: no byte savings`);
        continue;
      }
      await writeFile(disk(target), bytes);
      const info = await inspect(target);
      if (info.width !== width) throw new Error(`Wrong generated width: ${target}`);
      variants.push(info);
      console.log(`${target}: ${original.bytes} -> ${info.bytes} bytes`);
    }
    result[url] = { width: original.width, height: original.height, original, variants, srcset: srcset(original, variants) };
  }
  const favicon = await sharp(disk('/enki.webp'), { failOn: 'warning' })
    .resize({ width: 48, height: 48, fit: 'contain', background: { r: 0, g: 0, b: 0, alpha: 0 }, withoutEnlargement: true })
    .webp({ quality: 80, alphaQuality: 90, effort: 6 }).toBuffer();
  if (favicon.length > 4096) throw new Error('Favicon exceeds 4 KiB budget');
  await writeFile(disk(faviconUrl), favicon);
  result['/enki.webp'] = { ...result['/enki.webp'], favicon: await inspect(faviconUrl) };
  await writeFile(manifestPath, JSON.stringify(result, null, 2) + '\n');
}
async function verify() {
  const manifest = JSON.parse(await readFile(manifestPath, 'utf8'));
  if (!equal(Object.keys(manifest).sort(), [...sources].sort())) throw new Error('Wrong responsive manifest source set');
  for (const url of sources) {
    const entry = manifest[url];
    const original = await inspect(url);
    if (!equal(entry.original, original) || entry.width !== original.width || entry.height !== original.height) {
      throw new Error(`Original image or metadata changed: ${url}`);
    }
    const actual = [];
    for (const width of targets(url)) {
      const target = variantUrl(url, width);
      if (!existsSync(disk(target))) {
        if (url === '/enki.webp') throw new Error(`Missing logo variant: ${target}`);
        continue;
      }
      const info = await inspect(target);
      if (info.width !== width || width >= original.width || info.bytes >= original.bytes
          || Math.abs(info.height - original.height * width / original.width) > 1) {
        throw new Error(`Wrong dimensions or byte size: ${target}`);
      }
      actual.push(info);
    }
    if (!equal(entry.variants, actual) || entry.srcset !== srcset(original, actual)) {
      throw new Error(`Responsive assets differ from manifest: ${url}`);
    }
  }
  const icon = await inspect(faviconUrl);
  if (icon.width !== 48 || icon.height !== 48 || icon.bytes > 4096
      || !equal(manifest['/enki.webp'].favicon, icon)) {
    throw new Error('Favicon differs from manifest or exceeds size budget');
  }
  console.log('Responsive images and favicon verified: hashes, dimensions, full WebP decode and byte sizes.');
}
if (process.argv.length !== 3 || !['--generate', '--extend', '--verify'].includes(process.argv[2])) {
  throw new Error('Usage: node scripts/responsive-images.mjs --generate|--extend|--verify');
}
if (process.argv[2] === '--generate' || process.argv[2] === '--extend') await generate(process.argv[2] === '--extend');
await verify();
