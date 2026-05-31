import cv2
import os
import sys
import struct

GRID_W = 80
GRID_H = 30
SRC_W = GRID_W * 2
SRC_H = GRID_H * 4
TARGET_FPS = 15

def frame_to_braille(frame):
    resized = cv2.resize(frame, (SRC_W, SRC_H), interpolation=cv2.INTER_AREA)
    _, binary = cv2.threshold(resized, 128, 255, cv2.THRESH_BINARY)
    braille_chars = []
    for gy in range(GRID_H):
        for gx in range(GRID_W):
            dots = 0
            px = gx * 2
            py = gy * 4
            if binary[py, px] > 0:     dots |= 0x01
            if binary[py+1, px] > 0:   dots |= 0x02
            if binary[py+2, px] > 0:   dots |= 0x04
            if binary[py, px+1] > 0:   dots |= 0x08
            if binary[py+1, px+1] > 0: dots |= 0x10
            if binary[py+2, px+1] > 0: dots |= 0x20
            if binary[py+3, px] > 0:   dots |= 0x40
            if binary[py+3, px+1] > 0: dots |= 0x80
            braille_chars.append(0x2800 + dots)
    return braille_chars

def rle_encode(braille_chars):
    if not braille_chars:
        return []
    encoded = []
    prev = braille_chars[0]
    count = 1
    for ch in braille_chars[1:]:
        if ch == prev and count < 255:
            count += 1
        else:
            encoded.append((prev, count))
            prev = ch
            count = 1
    encoded.append((prev, count))
    return encoded

def main():
    video_path = os.path.join(os.path.dirname(__file__), '..', 'bad_apple.mp4')
    output_path = os.path.join(os.path.dirname(__file__), '..', 'src', 'bad_apple_frames.rs')
    bin_path = os.path.join(os.path.dirname(__file__), '..', 'bad_apple.bin')
    offsets_path = os.path.join(os.path.dirname(__file__), '..', 'bad_apple_offsets.bin')
    
    if not os.path.exists(video_path):
        print(f"ERROR: {video_path} not found!")
        sys.exit(1)
    
    cap = cv2.VideoCapture(video_path)
    if not cap.isOpened():
        print("ERROR: Could not open video!")
        sys.exit(1)
    
    video_fps = cap.get(cv2.CAP_PROP_FPS)
    total_frames = int(cap.get(cv2.CAP_PROP_FRAME_COUNT))
    duration = total_frames / video_fps
    frame_skip = max(1, int(video_fps / TARGET_FPS))
    
    print(f"Video: {video_fps} FPS, {total_frames} frames, {duration:.1f}s")
    print(f"Target: {TARGET_FPS} FPS (every {frame_skip} frames)")
    print(f"Grid: {GRID_W}x{GRID_H} braille cells ({SRC_W}x{SRC_H} pixels)")
    
    all_frames = []
    frame_idx = 0
    
    while True:
        ret, frame = cap.read()
        if not ret:
            break
        if frame_idx % frame_skip == 0:
            gray = cv2.cvtColor(frame, cv2.COLOR_BGR2GRAY)
            braille = frame_to_braille(gray)
            all_frames.append(braille)
            if len(all_frames) % 100 == 0:
                print(f"  Processed {len(all_frames)} frames...")
        frame_idx += 1
    
    cap.release()
    
    print(f"Total playback frames: {len(all_frames)}")
    print(f"Playback duration: {len(all_frames) / TARGET_FPS:.1f}s")
    
    full_size = len(all_frames) * GRID_W * GRID_H * 2
    print(f"Raw size: {full_size / 1024 / 1024:.1f} MB")
    
    total_rle = 0
    rle_frames = []
    for frame in all_frames:
        rle = rle_encode(frame)
        rle_frames.append(rle)
        total_rle += len(rle) * 2
    
    print(f"RLE size: ~{total_rle / 1024 / 1024:.1f} MB")
    
    all_rle_bytes = bytearray()
    frame_offsets = []
    
    for rle in rle_frames:
        frame_offsets.append(len(all_rle_bytes))
        for (ch, count) in rle:
            all_rle_bytes.append((ch >> 8) & 0xFF)
            all_rle_bytes.append(ch & 0xFF)
            all_rle_bytes.append(count)
    
    with open(bin_path, 'wb') as f:
        f.write(all_rle_bytes)
    print(f"Written RLE data: {bin_path} ({len(all_rle_bytes)} bytes)")
    
    with open(offsets_path, 'wb') as f:
        for off in frame_offsets:
            f.write(struct.pack('<I', off))
    print(f"Written offsets: {offsets_path} ({len(frame_offsets) * 4} bytes)")
    
    os.makedirs(os.path.dirname(output_path), exist_ok=True)
    
    with open(output_path, 'w') as f:
        f.write("pub const GRID_W: usize = %d;\n" % GRID_W)
        f.write("pub const GRID_H: usize = %d;\n" % GRID_H)
        f.write("pub const NUM_FRAMES: usize = %d;\n" % len(all_frames))
        f.write("pub const FPS: u64 = %d;\n\n" % TARGET_FPS)
        f.write('pub static BAD_APPLE_DATA: &[u8] = include_bytes!("../bad_apple.bin");\n\n')
        f.write('pub static FRAME_OFFSETS_RAW: &[u8] = include_bytes!("../bad_apple_offsets.bin");\n')
    
    print(f"Written Rust source: {output_path}")
    print(f"Done!")

if __name__ == '__main__':
    main()