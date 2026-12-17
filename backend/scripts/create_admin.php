<?php
/**
 * Otel Yönetim Paneli - Admin Oluşturma / Güncelleme Scripti (CLI & Localhost Web)
 *
 * CLI Kullanım:
 *   php scripts/create_admin.php
 *   php scripts/create_admin.php --username=admin --password=gizlisifre --name="Sistem Yöneticisi"
 *   php scripts/create_admin.php --username=admin --password=yenisifre --update
 *
 * XAMPP Web Kullanım:
 *   http://localhost/Yazilim-insasi/scripts/create_admin.php
 */

declare(strict_types=1);

/**
 * Proje kökündeki .env dosyasından (varsa) DATABASE_URL değerini okur.
 * Yoksa XAMPP varsayılanını döndürür.
 */
function loadDatabaseUrl(string $envPath): string
{
    $default = 'mysql://root:@127.0.0.1:3306/otel';

    $envVar = getenv('DATABASE_URL');
    if (is_string($envVar) && trim($envVar) !== '') {
        return trim($envVar);
    }

    if (!is_file($envPath)) {
        return $default;
    }

    $lines = file($envPath, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES);
    if ($lines === false) {
        return $default;
    }

    foreach ($lines as $line) {
        $line = trim($line);
        if ($line === '' || str_starts_with($line, '#')) {
            continue;
        }
        if (str_starts_with($line, 'DATABASE_URL=')) {
            $value = trim(substr($line, strlen('DATABASE_URL=')));
            $value = trim($value, "\"'");
            if ($value !== '') {
                return $value;
            }
        }
    }

    return $default;
}

/**
 * Kullanıcıdan CLI satırı okur.
 */
function promptLine(string $label): string
{
    echo $label;
    $line = fgets(STDIN);
    return $line === false ? '' : trim($line);
}

/**
 * Veritabanına bağlanır, veritabanı/tablo yoksa oluşturur ve admin ekler/günceller.
 *
 * @return array{ok: bool, message: string}
 */
function createOrUpdateAdmin(
    string $databaseUrl,
    string $username,
    string $password,
    string $adSoyad,
    bool $isUpdate
): array {
    $username = trim($username);
    $adSoyad = trim($adSoyad);

    if ($username === '') {
        return ['ok' => false, 'message' => 'Kullanıcı adı boş olamaz.'];
    }
    if (mb_strlen($username) > 50) {
        return ['ok' => false, 'message' => 'Kullanıcı adı en fazla 50 karakter olabilir.'];
    }
    if (strlen($password) < 1) {
        return ['ok' => false, 'message' => 'Şifre boş olamaz.'];
    }

    $parsed = parse_url($databaseUrl);
    if ($parsed === false || ($parsed['scheme'] ?? '') !== 'mysql') {
        return [
            'ok' => false,
            'message' => 'Geçersiz DATABASE_URL formatı. Beklenen: mysql://kullanici:sifre@host:port/veritabani',
        ];
    }

    $host = $parsed['host'] ?? '127.0.0.1';
    $port = (int)($parsed['port'] ?? 3306);
    $user = isset($parsed['user']) ? urldecode($parsed['user']) : 'root';
    $pass = isset($parsed['pass']) ? urldecode($parsed['pass']) : '';
    $dbName = ltrim($parsed['path'] ?? '', '/');

    if ($dbName === '' || !preg_match('/^[A-Za-z0-9_]+$/', $dbName)) {
        return ['ok' => false, 'message' => 'Geçersiz veritabanı adı.'];
    }

    $adSoyadValue = $adSoyad !== '' ? $adSoyad : null;
    $passwordHash = password_hash($password, PASSWORD_BCRYPT);
    if ($passwordHash === false) {
        return ['ok' => false, 'message' => 'Şifre hashlenemedi.'];
    }

    try {
        $dsn = sprintf('mysql:host=%s;port=%d;charset=utf8mb4', $host, $port);
        $pdo = new PDO($dsn, $user, $pass, [
            PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
            PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_ASSOC,
            PDO::ATTR_EMULATE_PREPARES => false,
        ]);

        $pdo->exec(
            "CREATE DATABASE IF NOT EXISTS `{$dbName}` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci"
        );
        $pdo->exec("USE `{$dbName}`");

        $pdo->exec(<<<SQL
            CREATE TABLE IF NOT EXISTS adminler (
                admin_id INT AUTO_INCREMENT PRIMARY KEY,
                kullanici_adi VARCHAR(50) NOT NULL UNIQUE,
                sifre_hash VARCHAR(255) NOT NULL,
                ad_soyad VARCHAR(100),
                olusturma_tarihi DATETIME DEFAULT CURRENT_TIMESTAMP
            ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
        SQL);

        $checkStmt = $pdo->prepare('SELECT admin_id FROM adminler WHERE kullanici_adi = :kullanici_adi LIMIT 1');
        $checkStmt->execute([':kullanici_adi' => $username]);
        $existing = $checkStmt->fetch();

        if ($existing) {
            if (!$isUpdate) {
                return [
                    'ok' => false,
                    'message' => "'{$username}' kullanıcı adlı admin zaten mevcut. Güncellemek için güncelleme seçeneğini kullanın.",
                ];
            }

            $updateStmt = $pdo->prepare(
                'UPDATE adminler SET sifre_hash = :sifre_hash, ad_soyad = COALESCE(:ad_soyad, ad_soyad) WHERE kullanici_adi = :kullanici_adi'
            );
            $updateStmt->execute([
                ':sifre_hash' => $passwordHash,
                ':ad_soyad' => $adSoyadValue,
                ':kullanici_adi' => $username,
            ]);

            return [
                'ok' => true,
                'message' => "'{$username}' admin hesabının şifresi/bilgileri güncellendi.",
            ];
        }

        $insertStmt = $pdo->prepare(
            'INSERT INTO adminler (kullanici_adi, sifre_hash, ad_soyad) VALUES (:kullanici_adi, :sifre_hash, :ad_soyad)'
        );
        $insertStmt->execute([
            ':kullanici_adi' => $username,
            ':sifre_hash' => $passwordHash,
            ':ad_soyad' => $adSoyadValue,
        ]);

        $newId = $pdo->lastInsertId();
        return [
            'ok' => true,
            'message' => "'{$username}' admin hesabı oluşturuldu (ID: {$newId}).",
        ];
    } catch (PDOException $e) {
        return ['ok' => false, 'message' => 'Veritabanı hatası: ' . $e->getMessage()];
    }
}

$envPath = is_file(dirname(__DIR__, 2) . DIRECTORY_SEPARATOR . '.env')
    ? dirname(__DIR__, 2) . DIRECTORY_SEPARATOR . '.env'
    : dirname(__DIR__) . DIRECTORY_SEPARATOR . '.env';
$databaseUrl = loadDatabaseUrl($envPath);

// CLI Modu
if (PHP_SAPI === 'cli') {
    $options = getopt('', ['username:', 'password:', 'name::', 'update', 'help']);

    if (isset($options['help'])) {
        echo <<<HELP
Otel Yönetim Paneli — Admin Oluşturma Scripti

Kullanım:
  php scripts/create_admin.php [SEÇENEKLER]

Seçenekler:
  --username=DEĞER   Admin kullanıcı adı
  --password=DEĞER   Admin şifresi
  --name=DEĞER       Ad Soyad (isteğe bağlı)
  --update           Mevcut kullanıcının şifresini ve adını günceller
  --help             Bu yardım mesajını gösterir

Not: .env yoksa XAMPP varsayılanı (mysql://root:@127.0.0.1:3306/otel) kullanılır.

HELP;
        exit(0);
    }

    $username = isset($options['username']) ? trim((string)$options['username']) : promptLine('Kullanıcı adı: ');
    $password = isset($options['password']) ? (string)$options['password'] : promptLine('Şifre: ');
    $adSoyad = array_key_exists('name', $options)
        ? trim((string)$options['name'])
        : promptLine('Ad Soyad (isteğe bağlı): ');
    $isUpdate = isset($options['update']);

    $result = createOrUpdateAdmin($databaseUrl, $username, $password, $adSoyad, $isUpdate);
    if ($result['ok']) {
        echo 'Başarılı: ' . $result['message'] . "\n";
        exit(0);
    }
    fwrite(STDERR, 'Hata: ' . $result['message'] . "\n");
    exit(1);
}

// Localhost Web Modu (XAMPP)
$remoteAddr = $_SERVER['REMOTE_ADDR'] ?? '';
if (!in_array($remoteAddr, ['127.0.0.1', '::1'], true)) {
    http_response_code(403);
    header('Content-Type: text/plain; charset=utf-8');
    echo '403 Yasak: Bu araca yalnızca localhost üzerinden erişilebilir.';
    exit;
}

$statusMsg = null;
$statusOk = false;

if ($_SERVER['REQUEST_METHOD'] === 'POST') {
    $username = (string)($_POST['kullanici_adi'] ?? '');
    $password = (string)($_POST['sifre'] ?? '');
    $adSoyad = (string)($_POST['ad_soyad'] ?? '');
    $isUpdate = isset($_POST['guncelle']);

    $result = createOrUpdateAdmin($databaseUrl, $username, $password, $adSoyad, $isUpdate);
    $statusOk = $result['ok'];
    $statusMsg = $result['message'];
}

header('Content-Type: text/html; charset=utf-8');
?>
<!DOCTYPE html>
<html lang="tr">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Admin Oluştur — Otel Yönetim Paneli</title>
    <style>
        * { box-sizing: border-box; }
        body {
            margin: 0;
            min-height: 100vh;
            display: flex;
            align-items: center;
            justify-content: center;
            padding: 24px;
            background: #ffffff;
            color: #000000;
            font-family: "Inter", system-ui, -apple-system, sans-serif;
            font-size: 14px;
        }
        .card {
            width: 100%;
            max-width: 420px;
            background: #ffffff;
            border: 1px solid #000000;
            border-radius: 15px;
            padding: 26px;
        }
        h1 { margin: 0 0 6px; font-size: 20px; }
        p { margin: 0 0 18px; color: #52525b; font-size: 13px; }
        .group { display: flex; flex-direction: column; gap: 6px; margin-bottom: 12px; }
        label { font-weight: 600; font-size: 13px; }
        .input {
            width: 100%;
            padding: 9px 13px;
            border: 1px solid #000000;
            border-radius: 15px;
            background: #ffffff;
            color: #000000;
            font-family: inherit;
            font-size: 14px;
        }
        .check-row {
            display: flex;
            align-items: center;
            gap: 8px;
            margin: 8px 0 16px;
            font-size: 13px;
        }
        .btn {
            width: 100%;
            padding: 10px 16px;
            border: 1px solid #000000;
            border-radius: 15px;
            background: #000000;
            color: #ffffff;
            font-family: inherit;
            font-size: 14px;
            font-weight: 600;
            cursor: pointer;
        }
        .btn:hover { background: #27272a; }
        .msg {
            margin-bottom: 14px;
            padding: 10px 14px;
            border: 1px solid #000000;
            border-radius: 15px;
            font-size: 13px;
            font-weight: 600;
            background: <?= $statusOk ? '#ffffff' : '#f4f4f5' ?>;
        }
    </style>
</head>
<body>
    <main class="card">
        <h1>Admin Hesabı Oluştur</h1>
        <p>XAMPP MySQL (<code>otel</code>) veritabanına yönetici ekler.</p>

        <?php if ($statusMsg !== null): ?>
            <div class="msg"><?= htmlspecialchars($statusMsg, ENT_QUOTES, 'UTF-8') ?></div>
        <?php endif; ?>

        <form method="post">
            <div class="group">
                <label for="kullanici_adi">Kullanıcı Adı</label>
                <input id="kullanici_adi" name="kullanici_adi" type="text" class="input" required>
            </div>
            <div class="group">
                <label for="sifre">Şifre</label>
                <input id="sifre" name="sifre" type="password" class="input" required>
            </div>
            <div class="group">
                <label for="ad_soyad">Ad Soyad (İsteğe Bağlı)</label>
                <input id="ad_soyad" name="ad_soyad" type="text" class="input">
            </div>
            <label class="check-row">
                <input type="checkbox" name="guncelle" value="1">
                <span>Mevcut admin varsa şifresini güncelle</span>
            </label>
            <button type="submit" class="btn">Admini Kaydet</button>
        </form>
    </main>
</body>
</html>
