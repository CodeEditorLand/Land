ARG HINDSIGHT_BASE
FROM ${HINDSIGHT_BASE}
COPY Extension/ /opt/land/extensions/
ENV PYTHONPATH=/opt/land/extensions
ENV HINDSIGHT_API_HTTP_EXTENSION=linguistic.http:LanguageExtension
RUN python3 -c 'from linguistic.http import LanguageExtension'
