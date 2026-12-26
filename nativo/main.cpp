// Anfitrión de las apps de LibilOS: abre la interfaz QML de una app y la une con su núcleo,
// que es otro proceso. Hablan con una línea de JSON por mensaje.
#include <QClipboard>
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
    Q_INVOKABLE void abrir(const QString &que) { correr({"open", que}); }
    Q_INVOKABLE void lanzar(const QString &escritorio, const QStringList &uris = {}) {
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
    QQuickWindow::setTextRenderType(QQuickWindow::QtTextRendering);
    // La pantalla virtual de los ensayos no admite todos los formatos sin transparencia.
    if (qEnvironmentVariableIsSet("LIBILOS_PRUEBA")) QQuickWindow::setDefaultAlphaBuffer(true);

    Sistema s; s.argumentos = args; s.app = app;
    QString ruta = app["nucleo"].toString();
    if (const QString r = qEnvironmentVariable("LIBILOS_NUCLEO"); !r.isEmpty()) ruta = r;
    Nucleo n(ruta);
    QQmlApplicationEngine e;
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
