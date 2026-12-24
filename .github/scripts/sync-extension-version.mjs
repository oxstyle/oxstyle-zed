#!/usr/bin/env node

import { execFileSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import process from 'node:process'

const check = process.argv.includes('--check')
const root = fileURLToPath(new URL('../..', import.meta.url))
const pkg = JSON.parse(readFileSync(`${root}/package.json`, 'utf8'))
const version = pkg.version
if (typeof version !== 'string' || version.length === 0) {
  console.error('package.json has no version')
  process.exit(1)
}

function newlineOf(text) {
  return text.includes('\r\n') ? '\r\n' : '\n'
}

function updateVersionInSection(text, sectionName) {
  const newline = newlineOf(text)
  let section = ''
  let updated = false
  const output = text
    .split(/\r?\n/)
    .map((line) => {
      const trimmed = line.trim()
      if (trimmed.startsWith('[') && trimmed.endsWith(']')) {
        section = trimmed
        return line
      }
      if (section === sectionName && /^version\s*=/.test(trimmed)) {
        updated = true
        return line.replace(/(version\s*=\s*")[^"]*(")/, `$1${version}$2`)
      }
      return line
    })
    .join(newline)
  if (!updated) {
    console.error(`TOML file has no version in ${sectionName}`)
    process.exit(1)
  }
  return output
}

function updateTopLevelTomlVersion(text) {
  const newline = newlineOf(text)
  let inSection = false
  let updated = false
  const output = text
    .split(/\r?\n/)
    .map((line) => {
      const trimmed = line.trim()
      if (trimmed.startsWith('[') && trimmed.endsWith(']')) {
        inSection = true
        return line
      }
      if (!inSection && /^version\s*=/.test(trimmed)) {
        updated = true
        return line.replace(/(version\s*=\s*")[^"]*(")/, `$1${version}$2`)
      }
      return line
    })
    .join(newline)
  if (!updated) {
    console.error('extension.toml has no top-level version')
    process.exit(1)
  }
  return output
}

// Cargo.lock has no public edit API, so patch the single [[package]] block with
// the requested name instead of reserializing the lockfile.
function updateLockPackageVersion(text, packageName) {
  const newline = newlineOf(text)
  const lines = text.split(/\r?\n/)
  let updated = false
  let index = 0
  while (index < lines.length) {
    if (lines[index].trim() !== '[[package]]') {
      index += 1
      continue
    }
    let end = index + 1
    while (end < lines.length && lines[end].trim() !== '[[package]]') {
      end += 1
    }
    const isPackage = lines
      .slice(index + 1, end)
      .some((line) => line.trim() === `name = "${packageName}"`)
    if (isPackage) {
      for (let lineIndex = index + 1; lineIndex < end; lineIndex += 1) {
        if (/^version\s*=/.test(lines[lineIndex].trim())) {
          lines[lineIndex] = lines[lineIndex].replace(
            /(version\s*=\s*")[^"]*(")/,
            `$1${version}$2`,
          )
          updated = true
          break
        }
      }
    }
    index = end
  }
  if (!updated) {
    console.error(`Cargo.lock has no version for package ${packageName}`)
    process.exit(1)
  }
  return lines.join(newline)
}

const updates = [
  { path: `${root}/extension.toml`, transform: updateTopLevelTomlVersion },
  {
    path: `${root}/Cargo.toml`,
    transform: (text) => updateVersionInSection(text, '[package]'),
  },
  {
    path: `${root}/Cargo.lock`,
    transform: (text) => updateLockPackageVersion(text, 'oxstyle-zed'),
  },
]

const mismatches = []
for (const update of updates) {
  const current = readFileSync(update.path, 'utf8')
  const content = update.transform(current)
  if (current === content) continue
  if (check) {
    mismatches.push(update.path.replace(`${root}/`, ''))
  } else {
    writeFileSync(update.path, content)
  }
}

const cargoMetadataArgs = [
  'metadata',
  '--locked',
  '--no-deps',
  '--format-version',
  '1',
]

if (check) {
  if (mismatches.length > 0) {
    console.error(
      `Release metadata is out of sync with package.json (${version}):\n` +
        mismatches.map((path) => `- ${path}`).join('\n') +
        '\nRun `pnpm run version` to regenerate it.',
    )
    process.exit(1)
  }
  execFileSync('cargo', cargoMetadataArgs, {
    cwd: root,
    stdio: ['ignore', 'ignore', 'inherit'],
  })
  console.log(`Release metadata agrees: ${version}`)
} else {
  execFileSync('cargo', cargoMetadataArgs, {
    cwd: root,
    stdio: ['ignore', 'ignore', 'inherit'],
  })
  console.log(`Synced release metadata to ${version}`)
}
