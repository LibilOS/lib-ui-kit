#include <QImageReader>
#include <QPainter>
#include <QPainterPath>
#include <QQuickImageProvider>
// Anfitrión de las apps de LibilOS: abre la interfaz QML de una app y la une con su núcleo,
// que es otro proceso. Hablan con una línea de JSON por mensaje.
#include <QClipboard>
#include <QDBusConnection>
#include <QDBusMessage>
#include <QDBusPendingCall>
#include <QDir>
#include <QFile>
#include <QFileSystemWatcher>
#include <QFontDatabase>
#include <QGuiApplication>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QLocalServer>
#include <QLocalSocket>
#include <QProcess>
#include <QSaveFile>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickItem>
#include <QQuickWindow>
#include <QStandardPaths>
#include <QTimer>
#include "ensayo.h"

static QVariantMap leer(const QString &ruta) {
    QFile f(ruta);
    return f.open(QIODevice::ReadOnly) ? QJsonDocument::fromJson(f.readAll()).object().toVariantMap() : QVariantMap();
}

class Nucleo : public QObject {
    Q_OBJECT
public:
    explicit Nucleo(const QString &ruta) : ruta(ruta) {
        if (ruta.isEmpty()) return;
        p.setProcessChannelMode(QProcess::ForwardedErrorChannel);
        connect(&p, &QProcess::readyReadStandardOutput, this, [this] {
            while (p.canReadLine()) emit evento(QJsonDocument::fromJson(p.readLine()).object().toVariantMap());
        });
        // Si falla, se abre otra vez y la app vuelve a pedir sus datos. Si insiste, se avisa.
        connect(&p, &QProcess::finished, this, [this](int, QProcess::ExitStatus) {
            if (cerrando) return;
            if (++fallos > 3) { emit evento({{"t", "sin_nucleo"}}); return; }
            QTimer::singleShot(400, this, [this] { p.start(this->ruta, args); emit reinicio(); });
        });
    }
    void iniciar(const QStringList &a) { args = a; if (!ruta.isEmpty()) p.start(ruta, args); }
    ~Nucleo() override { cerrando = true; p.closeWriteChannel(); if (!p.waitForFinished(1500)) p.kill(); }
    Q_INVOKABLE void orden(const QVariantMap &m) { p.write(QJsonDocument(QJsonObject::fromVariantMap(m)).toJson(QJsonDocument::Compact) + '\n'); }
signals:
    void evento(const QVariantMap &m);
    void reinicio();
private:
    QProcess p;
    QString ruta;
    QStringList args;
    int fallos = 0;
    bool cerrando = false;
};

class Sistema : public QObject {
    Q_OBJECT
    Q_PROPERTY(QVariantMap tema READ tema NOTIFY temaChanged)
    Q_PROPERTY(QStringList argumentos MEMBER argumentos CONSTANT)
    Q_PROPERTY(QVariantMap app MEMBER app CONSTANT)
public:
    Sistema() {
        carpeta = QStandardPaths::writableLocation(QStandardPaths::GenericConfigLocation) + "/libilos";
        QDir().mkpath(carpeta);
        // La Shell reemplaza el archivo, así que se vigila la carpeta.
        v.addPath(carpeta);
        connect(&v, &QFileSystemWatcher::directoryChanged, this, &Sistema::temaChanged);
    }
    QVariantMap tema() const { return leer(carpeta + "/shell.json"); }
    Q_INVOKABLE void copiar(const QString &t) { QGuiApplication::clipboard()->setText(t); }
    Q_INVOKABLE QString pegar() { return QGuiApplication::clipboard()->text(); }
    Q_INVOKABLE void mostrarTeclado() {
        QDBusConnection::sessionBus().asyncCall(QDBusMessage::createMethodCall(
            QStringLiteral("org.libilos.Teclado"), QStringLiteral("/org/libilos/Teclado"),
            QStringLiteral("org.libilos.Teclado"), QStringLiteral("Mostrar")));
    }
    Q_INVOKABLE void ocultarTeclado() {
        QDBusConnection::sessionBus().asyncCall(QDBusMessage::createMethodCall(
            QStringLiteral("org.libilos.Teclado"), QStringLiteral("/org/libilos/Teclado"),
            QStringLiteral("org.libilos.Teclado"), QStringLiteral("Ocultar")));
    }
    Q_INVOKABLE void abrir(const QString &que) { correr({"open", que}); }
    // Mismo archivo que muestra Ajustes en Privacidad: {"id.desktop": {"camara": true}}.
    Q_INVOKABLE QString permiso(const QString &cual) const {
        const auto v = leer(permisos()).value(app["id"].toString() + ".desktop").toMap().value(cual);
        return !v.isValid() ? "falta" : v.toBool() ? "si" : "no";
    }
    Q_INVOKABLE void darPermiso(const QString &cual, bool si) {
        QVariantMap t = leer(permisos()); const QString k = app["id"].toString() + ".desktop"; QVariantMap m = t[k].toMap(); m[cual] = si; t[k] = m;
        QDir().mkpath(QFileInfo(permisos()).path()); QSaveFile f(permisos());
        if (f.open(QIODevice::WriteOnly)) { f.write(QJsonDocument(QJsonObject::fromVariantMap(t)).toJson(QJsonDocument::Compact)); f.commit(); }
    }
    static QString permisos() { return QStandardPaths::writableLocation(QStandardPaths::GenericDataLocation) + "/libilos/permisos.json"; }
    Q_INVOKABLE void lanzar(QString escritorio, const QStringList &uris = {}) {
        if (escritorio.endsWith(".desktop")) escritorio.chop(8);
        for (const auto &d : QStandardPaths::standardLocations(QStandardPaths::GenericDataLocation))
            if (const QString f = d + "/applications/" + escritorio + ".desktop"; QFile::exists(f)) { correr(QStringList{"launch", f} + uris); return; }
    }
    // Apps que aceptan un tipo de contenido. «recibe» distingue compartir con una app de abrir con ella.
    Q_INVOKABLE QVariantList quienes(const QString &tipo, bool recibe) const {
        QVariantList v; QSet<QString> vistos;
        for (const auto &d : QStandardPaths::standardLocations(QStandardPaths::GenericDataLocation))
            for (const auto &i : QDir(d + "/applications").entryInfoList({"*.desktop"}, QDir::Files)) {
                const QString id = i.completeBaseName();
                if (vistos.contains(id) || id == QGuiApplication::desktopFileName()) continue;
                vistos << id;
                QFile f(i.filePath()); if (!f.open(QIODevice::ReadOnly)) continue;
                QVariantMap m; bool dentro = false;
                for (const auto &l : QString::fromUtf8(f.readAll()).split('\n')) {
                    if (l.startsWith('[')) dentro = l.startsWith("[Desktop Entry]");
                    else if (const int k = l.indexOf('='); dentro && k > 0) m[l.left(k)] = l.mid(k + 1).trimmed();
                }
                if (m["Hidden"].toString() == "true") continue;
                for (const auto &t : m[recibe ? "X-LibilOS-Recibe" : "MimeType"].toString().split(';', Qt::SkipEmptyParts))
                    if (t == tipo || (t.endsWith("/*") && tipo.startsWith(t.chopped(1)))) {
                        const QString n = m.value("Name[es]", m["Name"]).toString();
                        v << QVariantMap{{"id", id}, {"nombre", n}, {"icono", m["Icon"]}}; break;
                    }
            }
        return v;
    }
    QStringList argumentos;
    QVariantMap app;
signals:
    void temaChanged();
    // Otra apertura de la misma app: no se crea una segunda ventana.
    void abierta(const QStringList &argumentos);
private:
    // Las apps abiertas desde otra no heredan sus variables de prueba.
    static void correr(const QStringList &a) {
        QProcess p; auto e = QProcessEnvironment::systemEnvironment();
        for (const auto &k : e.keys()) if (k.startsWith("LIBILOS_")) e.remove(k);
        p.setProcessEnvironment(e); p.setProgram("gio"); p.setArguments(a); p.setStandardOutputFile(QProcess::nullDevice()); p.startDetached();
    }
    QString carpeta;
    QFileSystemWatcher v;
};

// Imágenes recortadas y con las cuatro esquinas redondas, decodificadas al tamaño que se verá.
// El id es base64url de «ruta|ancho|alto|radio|ajuste».
class Fotos : public QQuickImageProvider {
public:
    Fotos() : QQuickImageProvider(QQuickImageProvider::Image, QQmlImageProviderBase::ForceAsynchronousImageLoading) {}
    QImage requestImage(const QString &id, QSize *t, const QSize &) override {
        const QStringList p = QString::fromUtf8(QByteArray::fromPercentEncoding(id.toUtf8())).split(QLatin1Char('|'));
        if (p.size() < 5) return {};
        const int n = p.size();
        const QString ruta = p.mid(0, n - 4).join(QLatin1Char('|'));
        const int w = qBound(1, p[n - 4].toInt(), 2400), h = qBound(1, p[n - 3].toInt(), 4000);
        const qreal r = p[n - 2].toDouble();
        QImageReader l(ruta);
        l.setDecideFormatFromContent(true); l.setAutoTransform(true);
        QSize o = l.size();
        const bool giro = l.transformation() & QImageIOHandler::TransformationRotate90;
        if (o.isValid()) l.setScaledSize(o.scaled(giro ? QSize(h, w) : QSize(w, h), Qt::KeepAspectRatioByExpanding).boundedTo(o));
        QImage i = l.read();
        if (i.isNull()) return {};
        QImage f(w, h, QImage::Format_ARGB32_Premultiplied); f.fill(Qt::transparent);
        const QSize e = i.size().scaled(w, h, Qt::KeepAspectRatioByExpanding);
        QPainter d(&f); d.setRenderHints(QPainter::Antialiasing | QPainter::SmoothPixmapTransform);
        const qreal b = r;
        QPainterPath c; c.moveTo(r, 0); c.lineTo(w - r, 0); c.arcTo(w - 2 * r, 0, 2 * r, 2 * r, 90, -90); c.lineTo(w, h - r); c.arcTo(w - 2 * r, h - 2 * r, 2 * r, 2 * r, 0, -90); c.lineTo(b, h); c.arcTo(0, h - 2 * b, 2 * b, 2 * b, 270, -90); c.lineTo(0, r); c.arcTo(0, 0, 2 * r, 2 * r, 180, -90); c.closeSubpath();
        // Pintar con la imagen como relleno suaviza el borde; recortar no.
        QTransform m; m.translate((w - e.width()) / 2.0, (h - e.height()) / 2.0); m.scale(e.width() / qreal(i.width()), e.height() / qreal(i.height()));
        QBrush q(i); q.setTransform(m); d.fillPath(c, q); d.end();
        if (t) *t = f.size();
        return f;
    }
};

int main(int argc, char **argv) {
    if (argc < 2) { qCritical("Uso: libilos-app CARPETA [argumentos]"); return 2; }
    const QString base = QDir(QString::fromLocal8Bit(argv[1])).absolutePath();
    const QVariantMap app = leer(base + "/app.json");
    const QString id = app["id"].toString();
    if (id.isEmpty()) { qCritical("Falta app.json"); return 2; }
    QGuiApplication a(argc, argv);
    a.setApplicationName(id); a.setDesktopFileName(id); a.setApplicationDisplayName(app["nombre"].toString());
    const QStringList args = a.arguments().mid(2);

    // Una sola ventana por app, salvo que diga lo contrario.
    const QString z = QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation) + "/" + id + ".zocalo";
    QLocalServer unica;
    if (!app["varias"].toBool()) {
        QLocalSocket s; s.connectToServer(z);
        if (s.waitForConnected(200)) { s.write(QJsonDocument(QJsonObject{{"args", QJsonArray::fromStringList(args)}}).toJson(QJsonDocument::Compact) + '\n'); s.waitForBytesWritten(500); s.disconnectFromServer(); return 0; }
        QLocalServer::removeServer(z); unica.setSocketOptions(QLocalServer::UserAccessOption); unica.listen(z);
    }
    const QString kit = qEnvironmentVariable("LIBILOS_KIT", "/usr/share/libilos/kit");
    if (const int f = QFontDatabase::addApplicationFont(kit + "/fuentes/Gabarito.ttf"); f >= 0) a.setFont(QFont(QFontDatabase::applicationFontFamilies(f).value(0)));
    // La que se eligió en Ajustes, si sigue instalada.
    if (QFile p(QStandardPaths::writableLocation(QStandardPaths::GenericConfigLocation) + "/libilos/shell.json"); p.open(QIODevice::ReadOnly)) {
        const QString q = QJsonDocument::fromJson(p.readAll()).object()["fuente"].toString();
        if (!q.isEmpty() && QFontDatabase::hasFamily(q)) a.setFont(QFont(q));
    }
    QQuickWindow::setTextRenderType(QQuickWindow::QtTextRendering);
    // La pantalla virtual de los ensayos no admite todos los formatos sin transparencia.
    if (qEnvironmentVariableIsSet("LIBILOS_PRUEBA")) QQuickWindow::setDefaultAlphaBuffer(true);

    Sistema s; s.argumentos = args; s.app = app;
    QString ruta = app["nucleo"].toString();
    if (const QString r = qEnvironmentVariable("LIBILOS_NUCLEO"); !r.isEmpty()) ruta = r;
    Nucleo n(ruta);
    QQmlApplicationEngine e;
    e.addImageProvider(QStringLiteral("foto"), new Fotos);
    e.addImportPath(kit + "/qml");
    e.rootContext()->setContextProperty("nucleo", &n);
    e.rootContext()->setContextProperty("sistema", &s);
    // Antes que la interfaz, para que pueda pedir datos al crearse; las respuestas llegan después.
    n.iniciar(args);
    e.load(QUrl::fromLocalFile(base + "/qml/Main.qml"));
    if (e.rootObjects().isEmpty()) return 1;
    QObject::connect(&unica, &QLocalServer::newConnection, &s, [&] {
        auto *c = unica.nextPendingConnection();
        QObject::connect(c, &QLocalSocket::readyRead, c, [&, c] {
            while (c->canReadLine()) {
                const auto m = QJsonDocument::fromJson(c->readLine()).object().toVariantMap();
                emit s.abierta(m["args"].toStringList());
                if (auto *w = QGuiApplication::topLevelWindows().value(0)) { w->raise(); w->requestActivate(); }
            }
        });
        QObject::connect(c, &QLocalSocket::disconnected, c, &QObject::deleteLater);
    });
    if (const QString r = qEnvironmentVariable("LIBILOS_PRUEBA"); !r.isEmpty()) ensayo::servir(r, &n, [&n](const QVariantMap &m) { emit n.evento(m); });
    return a.exec();
}
#include "main.moc"
