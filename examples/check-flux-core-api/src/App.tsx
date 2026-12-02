import { json } from "@codemirror/lang-json";
import { invoke } from "@tauri-apps/api/core";
import CodeMirror from "@uiw/react-codemirror";
import { useCallback, useEffect, useRef, useState } from "react";
import { getGroups, FluxCoreWebSocket } from "tauri-plugin-flux-core-api";

import "./App.css";

function App() {
  const [response, setResponse] = useState("");
  const wsRef = useRef<FluxCoreWebSocket[]>([]);

  const format_json = useCallback(async (text: string) => {
    return await invoke<string>("cmd_format_json", { text });
  }, []);

  const check = useCallback(async () => {
    try {
      const data = await getGroups();
      const formattedJson = await format_json(JSON.stringify(data));
      setResponse(formattedJson);
    } catch (err: any) {
      setResponse(err.toString());
    }
  }, [format_json]);

  const connectFluxCoreConnsWs = useCallback(async () => {
    try {
      const ws = await FluxCoreWebSocket.connect_connections();
      console.log(ws.id, typeof ws.id);
      ws.addListener((msg) => {
        console.log(msg);
      });
      wsRef.current.push(ws);
    } catch (err: any) {
      setResponse(err.toString());
    }
  }, []);

  const closeFluxCoreConnsWs = useCallback(async () => {
    try {
      const ws = wsRef.current?.pop();
      console.log(ws?.id);
      ws?.close();
    } catch (err: any) {
      setResponse(err.toString());
    }
  }, []);

  useEffect(() => {
    const interval = setInterval(() => {
      FluxCoreWebSocket.get_all_instances().then((instances) => {
        instances.forEach((instance) => {
          console.log(instance);
        });
      });
    }, 1000);
    return () => clearInterval(interval);
  }, []);

  return (
    <main style={{ backgroundColor: "white" }}>
      <div className="row">
        <button type="button" onClick={() => check()}>
          Check
        </button>
        <button type="button" onClick={() => connectFluxCoreConnsWs()}>
          Connect FluxCore Connections
        </button>
        <button type="button" onClick={() => closeFluxCoreConnsWs()}>
          Disconnect FluxCore Connections
        </button>
      </div>
      <CodeMirror
        style={{ marginTop: "10px", textAlign: "left" }}
        width="100%"
        height="85dvh"
        minHeight="480px"
        value={response}
        theme={"dark"}
        extensions={[json()]}
      />
    </main>
  );
}

export default App;
