// Solo para las pruebas: busca, toca, escribe y lee lo que se ve en una ventana.
#pragma once
#include <QGuiApplication>
#include <QElapsedTimer>
#include <QInputMethodEvent>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QLocalServer>
#include <QLocalSocket>
#include <QMouseEvent>
#include <QQuickItem>
#include <QQuickWindow>
#include <QTimer>
#include <functional>

// Exportada por QtGui para QtTest; sin cabecera pública.
Q_GUI_EXPORT void qt_handleMouseEvent(QWindow *, const QPointF &, const QPointF &, Qt::MouseButtons, Qt::MouseButton, QEvent::Type, Qt::KeyboardModifiers, int);

namespace ensayo {
inline void recorrer(QQuickItem *i, const QRectF &recorte, const std::function<void(QQuickItem *, const QRectF &)> &f) {
    if (!i->isVisible() || i->opacity() < 0.05) return;
    QRectF r = i->mapRectToScene(QRectF(0, 0, i->width(), i->height()));
    const QRectF rec = i->clip() ? recorte.intersected(r) : recorte;
    f(i, r.intersected(recorte));
    auto hijos = i->childItems();
    std::stable_sort(hijos.begin(), hijos.end(), [](auto *a, auto *b) { return a->z() < b->z(); });
    for (auto *h : hijos) recorrer(h, rec, f);
}
inline QStringList textos(QQuickItem *i) {
    QStringList v;
    for (const char *k : {"text", "texto", "titulo", "nombre", "pista"}) if (const auto x = i->property(k); x.typeId() == QMetaType::QString && !x.toString().isEmpty()) v << x.toString();
    return v;
}
inline void raton(QQuickWindow *w, const QVariantList &ps, int paso, int fin) {
    const int n = ps.size();
    for (int i = 0; n && i <= n; ++i) {
        const auto q = ps[qMin(i, n - 1)].toList();
        const QPointF pt(q[0].toDouble(), q[1].toDouble());
        const auto t = i == 0 ? QEvent::MouseButtonPress : i == n ? QEvent::MouseButtonRelease : QEvent::MouseMove;
        QTimer::singleShot(i == n ? (n - 1) * paso + fin : i * paso, w, [w, pt, t] {
            // Por el mismo camino que un ratón real: así las listas reconocen el arrastre.
            static QElapsedTimer reloj; if (!reloj.isValid()) reloj.start();
            const bool suelta = t == QEvent::MouseButtonRelease;
            qt_handleMouseEvent(w, pt, w->mapToGlobal(pt), suelta ? Qt::NoButton : Qt::LeftButton, t == QEvent::MouseMove ? Qt::NoButton : Qt::LeftButton, t, Qt::NoModifier, int(reloj.elapsed()) + 1000);
        });
    }
}
// Órdenes: {t:…} mensaje del núcleo; {toca:"texto", n:0, fin:ms}; {p:[[x,y]…]}; {escribe:"…"}; {tecla:n}; {lee:true}
inline QJsonObject orden(QQuickWindow *w, const QVariantMap &m) {
    if (!w) return {{"error", "sin ventana"}};
    if (m.contains("toca")) {
        const QString q = m["toca"].toString(); QList<QPointF> v;
        for (int vuelta = 0; vuelta < 2 && v.isEmpty(); ++vuelta)
            recorrer(w->contentItem(), QRectF(0, 0, w->width(), w->height()), [&](QQuickItem *i, const QRectF &r) {
                if (r.width() < 2 || r.height() < 2) return;
                for (const auto &t : textos(i)) if (vuelta ? t.startsWith(q, Qt::CaseInsensitive) : t == q) { if (v.isEmpty() || QLineF(v.last(), r.center()).length() > 40) v << r.center(); else v.last() = r.center(); break; }
            });
        if (v.isEmpty()) return {{"error", "no se ve «" + q + "»"}};
        // Lo último dibujado está encima.
        const int n = m.value("n", v.size() - 1).toInt();
        const QPointF c = v.value(n, v.last());
        QVariantList camino; camino.append(QVariant(QVariantList{c.x(), c.y()}));
        raton(w, camino, 16, m.value("fin", 40).toInt());
        return {{"x", c.x()}, {"y", c.y()}, {"hallados", v.size()}};
    }
    if (m.contains("escribe")) {
        auto *i = w->activeFocusItem(); if (!i) return {{"error", "sin foco"}};
        QInputMethodEvent e; e.setCommitString(m["escribe"].toString()); QCoreApplication::sendEvent(i, &e); return {{"ok", true}};
    }
    if (m.contains("tecla")) {
        for (auto t : {QEvent::KeyPress, QEvent::KeyRelease}) { QKeyEvent e(t, m["tecla"].toInt(), Qt::NoModifier); QCoreApplication::sendEvent(w, &e); }
        return {{"ok", true}};
    }
    if (m.contains("medida")) { const auto q = m["medida"].toList(); w->resize(q[0].toInt(), q[1].toInt()); return {{"ok", true}}; }
    if (m.contains("p")) { raton(w, m["p"].toList(), m.value("ms", 16).toInt(), m.value("fin", 30).toInt()); return {{"ok", true}}; }
    QJsonArray a; int cortos = 0, chicos = 0; QStringList malos;
    recorrer(w->contentItem(), QRectF(0, 0, w->width(), w->height()), [&](QQuickItem *i, const QRectF &r) {
        if (r.width() < 1 || r.height() < 1) return;
        if (const auto t = i->property("text"); t.typeId() == QMetaType::QString && !t.toString().isEmpty()) {
            a << t.toString();
            if (i->property("truncated").toBool()) { ++cortos; malos << "cortado: " + t.toString().left(40); }
            if (const auto f = i->property("font").value<QFont>().pixelSize(); f > 0 && f < 14) { ++chicos; malos << "pequeño: " + t.toString().left(40); }
        }
    });
    return {{"textos", a}, {"cortados", cortos}, {"pequenos", chicos}, {"revisar", QJsonArray::fromStringList(malos)}, {"ancho", w->width()}, {"alto", w->height()}};
}
inline void servir(const QString &ruta, QObject *padre, std::function<void(const QVariantMap &)> mensaje) {
    auto *srv = new QLocalServer(padre);
    QLocalServer::removeServer(ruta);
    srv->setSocketOptions(QLocalServer::UserAccessOption);
    if (!srv->listen(ruta)) return;
    QObject::connect(srv, &QLocalServer::newConnection, padre, [=] {
        auto *c = srv->nextPendingConnection();
        QObject::connect(c, &QLocalSocket::readyRead, c, [=] {
            while (c->canReadLine()) {
                const auto m = QJsonDocument::fromJson(c->readLine()).object().toVariantMap();
                QJsonObject r{{"ok", true}};
                if (m.contains("t")) mensaje(m);
                else {
                    QQuickWindow *w = nullptr;
                    for (auto *x : QGuiApplication::topLevelWindows()) if (x->isVisible() && (!m.contains("w") || x->objectName() == m["w"].toString())) { w = qobject_cast<QQuickWindow *>(x); if (w) break; }
                    r = orden(w, m);
                }
                c->write(QJsonDocument(r).toJson(QJsonDocument::Compact) + '\n'); c->flush();
            }
        });
    });
}
}
