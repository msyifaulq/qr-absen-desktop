import axios from "axios";
import { getVersion } from "@tauri-apps/api/app";

let cachedAppVersion: string | null = null;
const getAppVersion = async (): Promise<string | null> => {
    if (cachedAppVersion) return cachedAppVersion;
    try {
        cachedAppVersion = await getVersion();
        return cachedAppVersion;
    } catch {
        return null;
    }
};

const api = axios.create({
    baseURL: import.meta.env.VITE_API_URL,
});

api.interceptors.request.use(async (config) => {
    const token = localStorage.getItem("token");

    if (token) {
        config.headers.Authorization = `Bearer ${token}`;
    }

    const appVersion = await getAppVersion();
    if (appVersion) {
        config.headers["X-App-Version"] = appVersion;
    }

    return config;
});

api.interceptors.response.use(
    (response) => response,
    (error) => {
        if (error.response?.status === 403) {
            localStorage.clear();
            setTimeout(() => {
                window.location.reload();
            }, 300);
        }

        return Promise.reject(error);
    }
);

export default api;