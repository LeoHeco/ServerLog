package io.github.leoheco.serlog.sink;

import static io.github.leoheco.serlog.layout.Text.quote;

import io.github.leoheco.serlog.Entry;
import io.github.leoheco.serlog.Level;
import io.github.leoheco.serlog.Queued;
import io.github.leoheco.serlog.SerlogException;
import io.github.leoheco.serlog.SinkBase;
import io.github.leoheco.serlog.internal.Hub;
import io.github.leoheco.serlog.internal.Units;
import java.io.IOException;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.time.Duration;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.stream.Collectors;

/// EchoWing HTTP alert sink for serious records: posts batches to `/api/v1/notify`. Only `error` and above unless
/// the slot sets a level or filter.
public final class EchoWingSink extends SinkBase<EchoWingSink> {
    private final String url;
    private String userId;
    private String appId;
    private List<String> channels = List.of();
    private List<String> to = List.of();
    private String urgency;
    private Duration timeout = Duration.ofSeconds(10);
    private boolean connect;
    private HttpClient client;

    /// Posts to `url`, such as `http://echowing:8080/api/v1/notify`.
    public EchoWingSink(String url) {
        this.url = url;
    }

    /// Sets the `X-USERID` header.
    public EchoWingSink userId(String userId) {
        this.userId = userId;
        return this;
    }

    /// Sets the `X-APPID` header.
    public EchoWingSink appId(String appId) {
        this.appId = appId;
        return this;
    }

    /// Sets target EchoWing channels.
    public EchoWingSink channels(String... channels) {
        this.channels = List.of(channels);
        return this;
    }

    /// Sets recipient overrides.
    public EchoWingSink to(String... to) {
        this.to = List.of(to);
        return this;
    }

    /// Overrides the alert urgency (`normal` or `urgent`).
    public EchoWingSink urgency(String urgency) {
        this.urgency = urgency;
        return this;
    }

    /// How long a request may take, 10 s by default.
    public EchoWingSink timeout(Duration timeout) {
        this.timeout = timeout;
        return this;
    }

    /// Whether to ask `GET /health` at start-up.
    public EchoWingSink connect(boolean connect) {
        this.connect = connect;
        return this;
    }

    @Override
    public String kind() {
        return "echowing";
    }

    @Override
    public boolean enabled(Level level, String target) {
        return slot().containsKey("level") || slot().containsKey("filter") || level.atLeast(Level.ERROR);
    }

    /// Builds the JSON payload for EchoWing `/api/v1/notify`.
    public String body(List<Entry> entries) {
        var m = Hub.meta();
        var top = entries.stream()
                .map(e -> e.record().level())
                .max(java.util.Comparator.comparingInt(Level::value))
                .orElse(Level.ERROR);
        var n = entries.size();
        var title = "[" + m.app() + "] " + n + " " + top.label(Hub.compat()) + " record" + (n == 1 ? "" : "s");
        var content = new StringBuilder();
        for (var e : entries) content.append(e.line()).append('\n');
        var urg = urgency != null && !urgency.isEmpty()
                ? urgency
                : (top.value() >= Level.FATAL.value() ? "urgent" : "normal");

        var sb = new StringBuilder();
        sb.append("{\"title\":").append(quote(title));
        sb.append(",\"content\":").append(quote(content.toString()));
        sb.append(",\"urgency\":").append(quote(urg));
        if (!channels.isEmpty()) {
            sb.append(",\"channels\":")
                    .append(channels.stream()
                            .map(io.github.leoheco.serlog.layout.Text::quote)
                            .collect(Collectors.joining(",", "[", "]")));
        }
        if (!to.isEmpty()) {
            sb.append(",\"to\":")
                    .append(to.stream()
                            .map(io.github.leoheco.serlog.layout.Text::quote)
                            .collect(Collectors.joining(",", "[", "]")));
        }
        sb.append(",\"metadata\":{\"level\":")
                .append(quote(top.id()))
                .append(",\"count\":")
                .append(n);
        if (!m.app().isEmpty()) sb.append(",\"app\":").append(quote(m.app()));
        if (!m.env().isEmpty()) sb.append(",\"env\":").append(quote(m.env()));
        if (!m.instance().isEmpty()) sb.append(",\"instance\":").append(quote(m.instance()));
        sb.append("}}");
        return sb.toString();
    }

    private synchronized HttpClient client() {
        if (client == null)
            client = HttpClient.newBuilder().connectTimeout(timeout).build();
        return client;
    }

    @Override
    public void emit(Entry entry) throws IOException, InterruptedException {
        emitBatch(List.of(entry));
    }

    @Override
    public void emitBatch(List<Entry> entries) throws IOException, InterruptedException {
        if (entries.isEmpty()) return;
        var m = Hub.meta();
        var uid = userId != null && !userId.isEmpty() ? userId : "serlog";
        var aid = appId != null && !appId.isEmpty() ? appId : (!m.app().isEmpty() ? m.app() : "serlog");
        var req = HttpRequest.newBuilder(URI.create(url))
                .timeout(timeout)
                .header("Content-Type", "application/json")
                .header("X-USERID", uid)
                .header("X-APPID", aid)
                .POST(HttpRequest.BodyPublishers.ofString(body(entries), StandardCharsets.UTF_8))
                .build();
        var status = client().send(req, HttpResponse.BodyHandlers.discarding()).statusCode();
        if (status / 100 == 2) return;
        if (status >= 400 && status < 500 && status != 429)
            throw new SerlogException.Rejected("echowing answered " + status);
        throw new IOException("echowing answered " + status);
    }

    @Override
    public void ready() throws IOException, InterruptedException {
        if (!url.startsWith("http://") && !url.startsWith("https://"))
            throw new SerlogException.Config("echowing url `" + url + "` is not http or https");
        if (urgency != null && !urgency.isEmpty() && !"normal".equals(urgency) && !"urgent".equals(urgency))
            throw new SerlogException.Config("echowing: `urgency` takes normal or urgent, not `" + urgency + "`");
        if (!connect) return;
        var i = url.indexOf("/api/v1/");
        var base = i >= 0 ? url.substring(0, i) : url.replaceAll("/+$", "");
        var req = HttpRequest.newBuilder(URI.create(base + "/health"))
                .timeout(timeout)
                .GET()
                .build();
        var status = client().send(req, HttpResponse.BodyHandlers.discarding()).statusCode();
        if (status / 100 != 2) throw new IOException("echowing /health answered " + status);
    }

    @Override
    public Optional<Queued> queued() {
        return Optional.of(new Queued(1024, 1000, Duration.ofMinutes(1), Queued.Full.DROP));
    }

    @Override
    public Optional<Map<String, Object>> options() {
        var o = new LinkedHashMap<String, Object>();
        o.put("url", url);
        if (userId != null && !userId.isEmpty()) o.put("user_id", userId);
        if (appId != null && !appId.isEmpty()) o.put("app_id", appId);
        if (!channels.isEmpty()) o.put("channels", channels);
        if (!to.isEmpty()) o.put("to", to);
        if (urgency != null && !urgency.isEmpty()) o.put("urgency", urgency);
        if (!timeout.equals(Duration.ofSeconds(10))) o.put("timeout", Units.showTime(timeout));
        if (connect) o.put("connect", true);
        return Optional.of(o);
    }
}
