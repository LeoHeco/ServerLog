package serlog

import (
	"bytes"
	"cmp"
	"context"
	"encoding/json"
	"fmt"
	"net/http"
	"slices"
	"strings"
	"time"
)

// EchoWing sends alert batches to EchoWing's `/api/v1/notify` HTTP endpoint. Only error and above unless the slot
// sets a level or filter.
type EchoWing struct {
	Slot
	URL      string
	UserID   string
	AppID    string
	Channels []string
	To       []string
	Urgency  string
	Timeout  time.Duration
	Connect  bool
	client   *http.Client
}

// Kind is "echowing".
func (ew *EchoWing) Kind() string { return "echowing" }

// Enabled lets only error and above through unless the slot sets a level or filter.
func (ew *EchoWing) Enabled(l Level, _ string) bool {
	return ew.Slot.Level != 0 || ew.Slot.Filter != "" || l >= LevelError
}

// DefaultQueue holds 1024 records, written 1000 at a time or a minute after the first.
func (ew *EchoWing) DefaultQueue() Queue {
	return Queue{Size: 1024, Batch: 1000, Wait: time.Minute, Full: "drop"}
}

func (ew *EchoWing) timeout() time.Duration { return cmp.Or(ew.Timeout, 10*time.Second) }

func (ew *EchoWing) http() *http.Client {
	if ew.client == nil {
		ew.client = &http.Client{Timeout: ew.timeout()}
	}
	return ew.client
}

// Body builds the JSON payload for EchoWing `/api/v1/notify`.
func (ew *EchoWing) Body(es []*Entry) string {
	id := meta()
	top := LevelTrace
	var text strings.Builder
	for _, e := range es {
		top = max(top, e.Record.Level)
		text.WriteString(e.Line() + "\n")
	}
	n := len(es)
	plural := "s"
	if n == 1 {
		plural = ""
	}
	urgency := ew.Urgency
	if urgency == "" {
		if top >= LevelFatal {
			urgency = "urgent"
		} else {
			urgency = "normal"
		}
	}
	metadata := map[string]any{
		"level": top.String(),
		"count": n,
	}
	if id.App != "" {
		metadata["app"] = id.App
	}
	if id.Env != "" {
		metadata["env"] = id.Env
	}
	if id.Instance != "" {
		metadata["instance"] = id.Instance
	}
	payload := map[string]any{
		"title":    fmt.Sprintf("[%s] %d %s record%s", id.App, n, top.Label(compat()), plural),
		"content":  text.String(),
		"urgency":  urgency,
		"metadata": metadata,
	}
	if len(ew.Channels) > 0 {
		payload["channels"] = ew.Channels
	}
	if len(ew.To) > 0 {
		payload["to"] = ew.To
	}
	b, _ := json.Marshal(payload)
	return string(b)
}

// Emit posts one entry.
func (ew *EchoWing) Emit(e *Entry) error { return ew.EmitBatch([]*Entry{e}) }

// EmitBatch posts a batch in one HTTP request.
func (ew *EchoWing) EmitBatch(es []*Entry) error {
	if len(es) == 0 {
		return nil
	}
	req, err := http.NewRequestWithContext(context.Background(), http.MethodPost, ew.URL, bytes.NewBufferString(ew.Body(es)))
	if err != nil {
		return err
	}
	m := meta()
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("X-USERID", cmp.Or(ew.UserID, "serlog"))
	req.Header.Set("X-APPID", cmp.Or(ew.AppID, m.App, "serlog"))
	resp, err := ew.http().Do(req)
	if err != nil {
		return err
	}
	resp.Body.Close()
	switch s := resp.StatusCode; {
	case s/100 == 2:
		return nil
	case s >= 400 && s < 500 && s != 429:
		return fmt.Errorf("echowing answered %d: %w", s, ErrRejected)
	default:
		return fmt.Errorf("echowing answered %d", s)
	}
}

// Ready checks the URL and urgency, and with Connect asks `GET /health`.
func (ew *EchoWing) Ready() error {
	if !strings.HasPrefix(ew.URL, "http://") && !strings.HasPrefix(ew.URL, "https://") {
		return configErr("echowing url `%s` is not http or https", ew.URL)
	}
	if ew.Urgency != "" && ew.Urgency != "normal" && ew.Urgency != "urgent" {
		return configErr("echowing: `urgency` is normal or urgent, not `%s`", ew.Urgency)
	}
	if !ew.Connect {
		return nil
	}
	base, _, ok := strings.Cut(ew.URL, "/api/v1/")
	if !ok {
		base = strings.TrimRight(ew.URL, "/")
	}
	resp, err := ew.http().Get(base + "/health")
	if err != nil {
		return err
	}
	resp.Body.Close()
	if resp.StatusCode/100 != 2 {
		return fmt.Errorf("echowing /health answered %d", resp.StatusCode)
	}
	return nil
}

// Options describes the sink for export.
func (ew *EchoWing) Options() map[string]any {
	o := map[string]any{"url": ew.URL}
	if ew.UserID != "" {
		o["user_id"] = ew.UserID
	}
	if ew.AppID != "" {
		o["app_id"] = ew.AppID
	}
	if len(ew.Channels) > 0 {
		o["channels"] = slices.Clone(ew.Channels)
	}
	if len(ew.To) > 0 {
		o["to"] = slices.Clone(ew.To)
	}
	if ew.Urgency != "" {
		o["urgency"] = ew.Urgency
	}
	if ew.timeout() != 10*time.Second {
		o["timeout"] = showTime(ew.timeout())
	}
	if ew.Connect {
		o["connect"] = true
	}
	return o
}
