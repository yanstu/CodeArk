import sharp from 'sharp'
import pngToIco from 'png-to-ico'
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'

const __filename = fileURLToPath(import.meta.url)
const __dirname = path.dirname(__filename)

const logoPath = path.join(__dirname, '../public/logo.svg')
const iconsDir = path.join(__dirname, '../src-tauri/icons')

// Ensure icons directory exists
if (!fs.existsSync(iconsDir)) {
  fs.mkdirSync(iconsDir, { recursive: true })
}

// Read the SVG file
const svgBuffer = fs.readFileSync(logoPath)

// Define sizes needed
const sizes = [
  { name: '32x32.png', size: 32 },
  { name: '64x64.png', size: 64 },
  { name: '128x128.png', size: 128 },
  { name: '128x128@2x.png', size: 256 },
  { name: 'icon.png', size: 512 },
  // Windows Store logos
  { name: 'StoreLogo.png', size: 50 },
  { name: 'Square30x30Logo.png', size: 30 },
  { name: 'Square44x44Logo.png', size: 44 },
  { name: 'Square71x71Logo.png', size: 71 },
  { name: 'Square89x89Logo.png', size: 89 },
  { name: 'Square107x107Logo.png', size: 107 },
  { name: 'Square142x142Logo.png', size: 142 },
  { name: 'Square150x150Logo.png', size: 150 },
  { name: 'Square284x284Logo.png', size: 284 },
  { name: 'Square310x310Logo.png', size: 310 },
]

async function generateIcons() {
  console.log('Generating icons from logo.svg...')

  // Generate PNG files
  for (const { name, size } of sizes) {
    const outputPath = path.join(iconsDir, name)
    await sharp(svgBuffer, { density: 300 })
      .resize(size, size)
      .png()
      .toFile(outputPath)
    console.log(`Generated: ${name}`)
  }

  // Generate ICO file (Windows)
  const icoSizes = [16, 24, 32, 48, 64, 128, 256]
  const icoPngs = []

  for (const size of icoSizes) {
    const pngBuffer = await sharp(svgBuffer, { density: 300 })
      .resize(size, size)
      .png()
      .toBuffer()
    icoPngs.push(pngBuffer)
  }

  const icoBuffer = await pngToIco(icoPngs)
  fs.writeFileSync(path.join(iconsDir, 'icon.ico'), icoBuffer)
  console.log('Generated: icon.ico')

  // Copy SVG file
  fs.copyFileSync(logoPath, path.join(iconsDir, 'icon.svg'))
  console.log('Copied: icon.svg')

  console.log('\nAll icons generated successfully!')
  console.log('Note: icon.icns (macOS) needs to be generated on macOS.')
}

generateIcons().catch(console.error)
