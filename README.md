# Market Cap - Circulating Supply API

API สำหรับคำนวณ Circulating Supply โดยการลบยอดคงเหลือจาก addresses ที่ต้องการ exclude ออกจาก max supply

## Features

- รองรับ RPC endpoint ที่กำหนดเอง
- กำหนด Max Supply ในหน่วย Wei (รองรับ U256)
- กำหนดรายการ addresses ที่ต้องการลบออก
- ส่งคืนข้อมูลทั้งในรูปแบบ Wei และ Decimal

## การติดตั้ง

```bash
# Clone repository
git clone <your-repo-url>
cd market_cap

# Build project
cargo build --release
```

## Configuration

สร้างไฟล์ `.env` จาก `.env.example`:

```bash
cp .env.example .env
```

แก้ไขค่าต่างๆ ในไฟล์ `.env`:

```env
# RPC Endpoint
RPC_URL=https://rpc.cthscan.com

# Max Supply ในหน่วย Wei
MAX_SUPPLY_WEI=100000000000000000000000000

# Addresses ที่ต้องการ exclude (คั่นด้วย comma)
EXCLUDED_ADDRESSES=0x0000000000000000000000000000000000000000,0x000000000000000000000000000000000000dEaD

# Server configuration
HOST=127.0.0.1
PORT=8080
```

## การใช้งาน

### รัน Server

#### วิธีที่ 1: ใช้ Docker Compose (แนะนำ)

```bash
# สร้างไฟล์ .env
cp .env.example .env

# แก้ไขค่าใน .env ตามต้องการ

# Build และรัน
docker-compose up -d

# ดู logs
docker-compose logs -f

# หยุด service
docker-compose down
```

#### วิธีที่ 2: ใช้ Docker โดยตรง

```bash
# Build image
docker build -t market_cap:latest .

# รัน container
docker run -d \
  --name market_cap \
  -p 8080:8080 \
  -e RPC_URL=https://rpc.cthscan.com \
  -e MAX_SUPPLY_WEI=10000000000000000000000000000 \
  -e EXCLUDED_ADDRESSES=0x0000000000000000000000000000000000000000,0x000000000000000000000000000000000000dEaD \
  market_cap:latest
```

#### วิธีที่ 3: รัน Rust โดยตรง

```bash
cargo run --release
```

หรือ

```bash
./target/release/market_cap
```

### API Endpoints

#### GET /circulating-supply

คำนวณและส่งคืน Circulating Supply

**Response:**

```
94692615002.208377
```

ส่งคืนค่า circulating supply ในรูปแบบ decimal (6 ตำแหน่ง)

#### GET /health

Health check endpoint

**Response:**

```
OK
```

## ตัวอย่างการเรียกใช้

```bash
# ดูข้อมูล circulating supply
curl http://localhost:8080/circulating-supply

# Health check
curl http://localhost:8080/health
```

## โครงสร้างโปรเจกต์

```
market_cap/
├── src/
│   ├── main.rs          # Entry point และ server setup
│   ├── config.rs        # Configuration management
│   ├── handlers.rs      # API request handlers
│   └── services.rs      # Business logic
├── Cargo.toml           # Dependencies
├── Dockerfile           # Multi-stage Docker build
├── docker-compose.yml   # Docker Compose configuration
├── .dockerignore        # Docker ignore file
├── .env.example         # ตัวอย่าง configuration
├── .gitignore           # Git ignore file
└── README.md           # Documentation
```

## Dependencies

- `actix-web` - Web framework
- `ethers` - Ethereum library สำหรับเชื่อมต่อ RPC และจัดการ types
- `serde` - Serialization/Deserialization
- `tokio` - Async runtime
- `dotenv` - Environment variable management

## การพัฒนาต่อ

สามารถขยายความสามารถเพิ่มเติมได้ เช่น:

- เพิ่ม caching เพื่อลด RPC calls
- เพิ่ม rate limiting
- เพิ่ม authentication
- รองรับ token contract address สำหรับเช็ค balance
- เพิ่ม metrics และ monitoring

## License

MIT
