import raw from '../../app.config.json';

/** Build-time configuration (edit launcher/app.config.json before building). */
export const config = raw as {
	microsoftClientId: string;
	discordClientId: string;
	userAgent: string;
	minecraftVersion: string;
	fabricApiProjectId: string;
};
